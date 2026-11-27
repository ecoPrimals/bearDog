// SPDX-License-Identifier: AGPL-3.0-or-later

//! Unified primal identity signing.
//!
//! Derives a single Ed25519 keypair per runtime identity (primal name + node ID).
//! All subsystems that need to sign on behalf of the primal (capability
//! announcements, ionic bonds, contract signing, neural registration) use this
//! shared derivation so verifiers see **one** public key per primal instance.
//!
//! The seed is `HMAC-SHA256(device secret, "primal-identity-key-v2" 0x00 name 0x00 node_id)`.
//!
//! The device secret is what makes the key this device's own: the name and the node
//! ID are public, so a key derived from them alone could be rebuilt by anyone who
//! knows them. The secret is the first of these that is set and at least 32
//! characters long:
//!
//! 1. `BEARDOG_MASTER_KEY`
//! 2. `BEARDOG_FAMILY_SEED`
//! 3. `FAMILY_SEED`
//! 4. the `.family.seed` file in the working directory
//!
//! With none of them, a random secret is made for the life of the process: the
//! identity then cannot be rebuilt by others, but it changes at every restart.
//!
//! A family seed that several devices share lets each of them compute the others'
//! identity keys. Give every device its own `BEARDOG_MASTER_KEY` (or its own seed).
//!
//! Verifiers never derive another primal's key. They use the public key that comes
//! with a signature, or one registered through `auth.exchange_trust`.

use base64::Engine;
use beardog_config::env_keys;
use beardog_core::crypto_service::algorithms::hashing;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};
use std::sync::OnceLock;
use zeroize::Zeroizing;

/// Shortest device secret taken from the environment (characters).
const MIN_SECRET_LEN: usize = 32;
const DOMAIN: &[u8] = b"primal-identity-key-v2";

/// The seed of the identity key for `(primal_name, node_id)` on a device holding `secret`.
///
/// Deterministic in all three; without `secret` the seed cannot be computed.
#[must_use]
pub fn identity_seed(secret: &[u8], primal_name: &str, node_id: &str) -> Zeroizing<[u8; 32]> {
    let mut message = Vec::with_capacity(DOMAIN.len() + primal_name.len() + node_id.len() + 2);
    message.extend_from_slice(DOMAIN);
    message.push(0);
    message.extend_from_slice(primal_name.as_bytes());
    message.push(0);
    message.extend_from_slice(node_id.as_bytes());

    let mut seed = Zeroizing::new([0u8; 32]);
    match hashing::hmac_sha256(secret, &message).map(Zeroizing::new) {
        Ok(tag) if tag.len() == seed.len() => seed.copy_from_slice(&tag),
        // HMAC takes a key of any length, so this arm is not reached. It still depends on
        // the secret, so no failure can turn the key into one others could compute.
        _ => {
            let mut h = Sha256::new();
            h.update((secret.len() as u64).to_be_bytes());
            h.update(secret);
            h.update(&message);
            seed.copy_from_slice(&h.finalize());
        }
    }
    seed
}

/// This device's secret, read once: the environment does not change under a running primal.
fn device_secret() -> &'static [u8] {
    static SECRET: OnceLock<Zeroizing<Vec<u8>>> = OnceLock::new();
    SECRET.get_or_init(|| {
        let from_env = [
            env_keys::ENV_MASTER_KEY,
            env_keys::ENV_FAMILY_SEED_PREFIXED,
            env_keys::ENV_FAMILY_SEED,
        ]
        .into_iter()
        .find_map(|key| {
            let value = beardog_errors::process_env::var(key).ok()?;
            let value = value.trim();
            (value.len() >= MIN_SECRET_LEN).then(|| value.as_bytes().to_vec())
        });
        // Same last resort as the BTSP seed loader: a seed file in the working directory.
        let from_file = || {
            let bytes = Zeroizing::new(std::fs::read(".family.seed").ok()?);
            let value = bytes.trim_ascii();
            (value.len() >= MIN_SECRET_LEN).then(|| value.to_vec())
        };
        Zeroizing::new(from_env.or_else(from_file).unwrap_or_else(|| {
            use rand::RngCore;
            let mut random = vec![0u8; 32];
            rand::rng().fill_bytes(&mut random);
            tracing::warn!(
                "No device secret set (BEARDOG_MASTER_KEY, BEARDOG_FAMILY_SEED or .family.seed) — the primal \
                 identity key is random for this run and will change at the next restart."
            );
            random
        }))
    })
}

/// Derive the primal's Ed25519 signing key from its runtime identity and this device's secret.
///
/// Deterministic on a device: the same `(primal_name, node_id)` yields the same key for
/// as long as the device secret stays the same.
#[must_use]
pub fn derive_primal_signing_key(primal_name: &str, node_id: &str) -> SigningKey {
    SigningKey::from_bytes(&identity_seed(device_secret(), primal_name, node_id))
}

/// Derive the primal's Ed25519 verifying (public) key.
#[must_use]
pub fn derive_primal_verifying_key(primal_name: &str, node_id: &str) -> VerifyingKey {
    derive_primal_signing_key(primal_name, node_id).verifying_key()
}
/// Sign arbitrary bytes with the primal's identity key.
///
/// Returns `(signature_base64, public_key_base64)` using standard base64.
#[must_use]
pub fn sign_with_primal_identity(
    primal_name: &str,
    node_id: &str,
    message: &[u8],
) -> (String, String) {
    let b64 = &base64::engine::general_purpose::STANDARD;
    let signing_key = derive_primal_signing_key(primal_name, node_id);
    let verifying_key = signing_key.verifying_key();
    let signature = signing_key.sign(message);
    (
        b64.encode(signature.to_bytes()),
        b64.encode(verifying_key.as_bytes()),
    )
}

/// Build the canonical bytes for a capability announcement signature.
///
/// The signed payload is `SHA-256(primal || ":" || version || ":" || sorted_methods)`.
/// Hash-then-sign ensures the signed message is a fixed 32 bytes regardless of
/// method count, and the canonical form is unambiguous for any verifier.
#[must_use]
pub fn canonical_announcement_message(
    primal_name: &str,
    version: &str,
    methods: &[impl AsRef<str>],
) -> Vec<u8> {
    let mut sorted: Vec<&str> = methods.iter().map(AsRef::as_ref).collect();
    sorted.sort_unstable();

    let mut h = Sha256::new();
    h.update(primal_name.as_bytes());
    h.update(b":");
    h.update(version.as_bytes());
    h.update(b":");
    for m in &sorted {
        h.update(m.as_bytes());
        h.update(b",");
    }
    h.finalize().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::STANDARD as BASE64;
    use ed25519_dalek::Verifier;

    #[test]
    fn deterministic_key_derivation() {
        let k1 = derive_primal_signing_key("beardog", "node-1");
        let k2 = derive_primal_signing_key("beardog", "node-1");
        assert_eq!(k1.to_bytes(), k2.to_bytes());
    }

    #[test]
    fn different_names_yield_different_keys() {
        let k1 = derive_primal_signing_key("beardog", "node-1");
        let k2 = derive_primal_signing_key("songbird", "node-1");
        assert_ne!(k1.to_bytes(), k2.to_bytes());
    }

    #[test]
    fn the_names_alone_do_not_give_the_key() {
        // What anyone could compute from the public name and node id (the derivation this replaced).
        let from_names: [u8; 32] = {
            let mut h = Sha256::new();
            h.update(b"primal-identity-key:");
            h.update(b"beardog");
            h.update(b":");
            h.update(b"node-1");
            h.finalize().into()
        };
        let ours = derive_primal_signing_key("beardog", "node-1");
        assert_ne!(ours.to_bytes(), from_names);
        assert_ne!(
            ours.verifying_key(),
            SigningKey::from_bytes(&from_names).verifying_key()
        );
    }

    #[test]
    fn the_same_secret_gives_the_same_key_and_another_secret_another() {
        let secret_a = [7u8; 32];
        let secret_b = [8u8; 32];
        assert_eq!(
            *identity_seed(&secret_a, "beardog", "node-1"),
            *identity_seed(&secret_a, "beardog", "node-1"),
        );
        assert_ne!(
            *identity_seed(&secret_a, "beardog", "node-1"),
            *identity_seed(&secret_b, "beardog", "node-1"),
        );
    }

    #[test]
    fn name_and_node_cannot_be_shifted_into_each_other() {
        let secret = [7u8; 32];
        assert_ne!(
            *identity_seed(&secret, "bear", "dog:node-1"),
            *identity_seed(&secret, "bear:dog", "node-1"),
        );
        assert_ne!(
            *identity_seed(&secret, "beardog", "node-1"),
            *identity_seed(&secret, "beardognode-1", ""),
        );
    }

    #[test]
    fn sign_and_verify_roundtrip() {
        let (sig_b64, pk_b64) = sign_with_primal_identity("beardog", "node-1", b"hello");
        let pk_bytes: [u8; 32] = BASE64.decode(&pk_b64).unwrap().try_into().unwrap();
        let sig_bytes: [u8; 64] = BASE64.decode(&sig_b64).unwrap().try_into().unwrap();
        let vk = VerifyingKey::from_bytes(&pk_bytes).unwrap();
        let sig = ed25519_dalek::Signature::from_bytes(&sig_bytes);
        assert!(vk.verify(b"hello", &sig).is_ok());
    }

    #[test]
    fn canonical_message_sorts_methods() {
        let methods_a = vec!["z.foo".to_string(), "a.bar".to_string()];
        let methods_b = vec!["a.bar".to_string(), "z.foo".to_string()];
        assert_eq!(
            canonical_announcement_message("p", "1.0", &methods_a),
            canonical_announcement_message("p", "1.0", &methods_b),
        );
    }

    #[test]
    fn canonical_message_differs_on_version() {
        let m = vec!["a.b".to_string()];
        assert_ne!(
            canonical_announcement_message("p", "1.0", &m),
            canonical_announcement_message("p", "2.0", &m),
        );
    }
}
