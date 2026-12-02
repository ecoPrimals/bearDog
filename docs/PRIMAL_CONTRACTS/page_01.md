# PRIMAL CONTRACTS — page 1 of 2

# 🔌 BearDog Primal Contracts - JSON-RPC API Specification

**Version**: 4.2.0  
**Date**: Jul 25, 2026  
**Status**: Production Stable  
**Protocol**: JSON-RPC 2.0 over Unix Domain Sockets

═══════════════════════════════════════════════════════════════════

## 🎯 **OVERVIEW**

BearDog exposes its cryptographic and genetic capabilities through a JSON-RPC 2.0 interface over Unix domain sockets. This allows any primal to discover and use BearDog's services at runtime without compile-time dependencies.

### **Philosophy: Primal Self-Knowledge**

- **BearDog knows**: Its own capabilities (crypto, genetics, HSM)
- **BearDog discovers**: Other primals via Dark Forest beacons (runtime)
- **No compile-time coupling**: Primals communicate via JSON-RPC

### **Transport**

**Primary**: Unix Domain Sockets
- Path: `/run/user/$UID/biomeos/beardog.sock` (Linux)
- Protocol: JSON-RPC 2.0 over NDJSON (newline-delimited JSON)
- Encoding: UTF-8
- Authentication: Ionic tokens (Ed25519-signed, JH-1) + family lineage (genetic)

**TCP** (Android, Windows, cross-host)
- Discovered via: `~/.config/biomeos/beardog.sock` (contains `tcp:IP:PORT`)
- Protocol: JSON-RPC 2.0 over NDJSON or BTSP encrypted frames
- Default port: 9100 (opt-in via `--port` or `BEARDOG_TCP_IPC_PORT`; 9190 is metrics)

**Named Pipes** (Windows)
- Protocol: Same JSON-RPC 2.0 over NDJSON

═══════════════════════════════════════════════════════════════════

## 📚 **API CATEGORIES**

BearDog provides **231 dispatchable JSON-RPC methods** (219 via `HandlerRegistry` + 12 pre-dispatch gate methods) organized into 18 handler categories, plus 13 route aliases for backward compatibility.

> **SSOT**: Call `rpc.methods` or `capabilities.list` for the live method inventory.

### **1. Core Cryptography** (106 methods — `CryptoHandler`)
- Signatures: Ed25519, ECDSA (P-256, P-384), RSA (PKCS#1, PSS)
- Key Exchange: X25519, ECDH (P-256, P-384)
- Encryption: ChaCha20-Poly1305, AES-GCM (128, 256)
- Hashing: BLAKE3, SHA-256/384/512, SHA-1, SHA3-256
- HMAC: SHA-256/384/512, BLAKE3, HMAC verify
- KDF: HKDF-SHA256, Argon2id, PBKDF2-SHA256, bcrypt, scrypt
- Genetic: lineage derivation, entropy mixing, challenge-response, certificates
- TLS 1.3: secret derivation, handshake signing, finished verify data
- TLS 1.2: PRF derivation (`crypto.kdf.tls12_prf`)
- ECDHE: P-256/P-384 ephemeral generate + compute shared
- AEAD: TLS-style `crypto.aead.aes_{128,256}_gcm.{encrypt,decrypt}`
- Tor v3: onion address, ntor handshake, cell encrypt/decrypt, KDF
- Semantic aliases: `crypto.sign`, `crypto.verify`, `crypto.encrypt`, `crypto.decrypt`, `crypto.hash`, `crypto.hmac`, `crypto.generate_keypair`, `crypto.derive_secret`
- Lineage queries: `lineage.list`, `lineage.verify`, `lineage.get`
- Purpose keys: `crypto.derive_purpose_key`, `crypto.derive_public_key`, `crypto.seed_fingerprint`
- Namespaced: `beardog.crypto.*` (13 methods), `crypto.ed25519.*` (2)

### **2. Ionic Bond** (12 methods — `IonicBondHandler`)
- Lifecycle: `crypto.ionic_bond.propose`, `.accept`, `.seal`, `.verify`, `.verify_proposal`, `.revoke`, `.list`
- Contract signing: `crypto.sign_contract`, `crypto.verify_contract`
- Cross-family contracts: `crypto.contract.propose`, `.countersign`, `.verify`

### **3. BTSP Tunnel** (36 methods — `BtspHandler`)
- Semantic surface: `btsp.contact.exchange`, `btsp.tunnel.{establish,encrypt,decrypt,status,close}`
- Legacy aliases: `btsp.exchange_contacts`, `btsp.establish`, `btsp.encrypt`, `btsp.decrypt`, `btsp.status`, `btsp.close`
- Server surface: `btsp.server.*`, `btsp.configure_tls`, `btsp.verify_peer`, `btsp.negotiate`, `btsp.tunnel_send_http`

### **4. Security** (19 methods — `SecurityHandler`)
- Trust evaluation, consent management, birdsong verification
- JWT: `security.generate_jwt_secret`, `security.jwt_secret`
- Lineage: `security.verify_lineage`, `security.evaluate`, `security.evaluate_trust`
- Namespaced: `beardog.generate_jwt_secret`, `beardog.jwt_secret`, `trust.*`

### **5. Capabilities & Introspection** (10 + 3 methods — `CapabilitiesHandler` + `IntrospectionHandler`)
- Discovery: `capabilities.list`, `capability.list`, `discover_capabilities`, `get_capabilities`
- Identity: `identity.get`, `get_identity`, `primal.capabilities`, `primal.info`
- Introspection: `rpc.methods`, `whoami`, `identity`

### **6. Health** (7 methods — `HealthHandler`)
- `health.liveness`, `health.readiness`, `health.check`
- Legacy: `ping`, `health`, `status`, `check`

### **7. Beacon (Dark Forest)** (7 methods — `BeaconHandler`)
- `beacon.generate`, `beacon.get_id`, `beacon.encrypt`, `beacon.try_decrypt`
- `beacon.try_decrypt_any`, `beacon.list_known`, `beacon.add_known`

### **8. Secret Storage** (4 methods — `SecretsHandler`)
- `secrets.store`, `secrets.retrieve`, `secrets.list`, `secrets.delete`

### **9. Graph Security** (3 methods — `GraphSecurityHandler`)
- `graph.validate_template`, `graph.audit_origin`, `graph.authorize_modification`

### **10. FIDO2** (3 methods — `Fido2Handler`)
- `beardog.fido2.discover`, `beardog.fido2.register`, `beardog.fido2.authenticate`

### **11. Encryption** (2 methods — `EncryptionHandler`)
- `encryption.encrypt`, `encryption.decrypt`

### **12. Federation** (2 methods — `FederationHandler`)
- `federation.verify_family_member`, `federation.derive_subfed_key`

### **13. Relay** (1 method — `RelayHandler`)
- `relay.authorize` — Lineage-gated relay authorization

### **14. Auth & Ionic Token Lifecycle** (11 methods — pre-dispatch gate, JH-0/JH-1/JH-11)
- `auth.check` — caller authentication status (includes validated claims)
- `auth.mode` — enforcement mode (permissive/enforced)
- `auth.peer_info` — peer credential inspection (SO_PEERCRED on Unix)
- `auth.issue_ionic` — issue Ed25519-signed ionic capability token
- `auth.verify_ionic` — verify ionic token, return claims or error
- `auth.issue_session` — issue scoped session token (TTL-aware, `content.*` scope)
- `auth.public_key` — return primal's Ed25519 public key (base64/hex/DID)
- `auth.trust_issuer` — register a remote gate's Ed25519 key as trusted issuer (requires BTSP/ionic/UDS)
- `auth.exchange_trust` — mutual trust exchange over BTSP channel (returns local key for reciprocal registration)
- `auth.trusted_issuers` — list all registered trusted issuers
- `auth.events.poll` — poll auth event bus (trust registrations, key exchanges)

### **15. Identity** (1 method — pre-dispatch gate)
- `identity.create` — generate ephemeral Ed25519 caller keypair + DID

### **Route Aliases** (13 — remapped before dispatch)
- 8 bare-name crypto aliases: `sign_ed25519`, `verify_ed25519`, `x25519_*`, `chacha20_poly1305_*`, `hmac_sha256`, `blake3_hash`
- 5 bonding aliases: `bonding.propose`, `bonding.accept`, `bonding.status`, `bonding.terminate`, `bonding.modify_scope`

═══════════════════════════════════════════════════════════════════

## 🔐 **CORE CRYPTOGRAPHY**

### **Ed25519 Signature**

**Method**: `crypto.sign_ed25519`  
**Semantic alias**: `crypto.sign` (routes to the same handler)  
**Additional aliases**: `crypto.ed25519.sign`, `beardog.crypto.sign_ed25519`

**Key model**: BearDog derives Ed25519 keys internally from `key_id` + `purpose` via BLAKE3 KDF. Callers never supply private key material. The same `(key_id, purpose)` pair always produces the same keypair.

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "crypto.sign",
  "params": {
    "message": "base64_encoded_bytes_to_sign",
    "key_id": "default_signing_key",
    "purpose": "general"
  },
  "id": 1
}
```

| Param | Required | Default | Description |
|-------|----------|---------|-------------|
| `message` | **Yes** | — | Standard Base64 of the raw bytes to sign |
| `key_id` | No | `"default_signing_key"` | Key identifier for deterministic derivation |
| `purpose` | No | `"general"` | Purpose qualifier for key derivation context |

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "signature": "base64_encoded_signature_64_bytes",
    "algorithm": "Ed25519",
    "key_id": "default_signing_key",
    "public_key": "base64_encoded_public_key_32_bytes"
  },
  "id": 1
}
```

**Signing contract**: BearDog signs the decoded bytes of `message` using Ed25519 (RFC 8032). It has no knowledge of what the bytes represent — callers are responsible for domain separation. For cross-primal workflows (e.g. LoamSpine entry signing, RootPulse commit signing), the orchestrator should encode the structured data as bytes and pass them via `message`. BearDog does not accept a `data` or `did` parameter on this method.

**Performance**: ~50-100μs

---

### **DID Key Derivation**

**Method**: `crypto.did_from_key`

Derives a W3C `did:key` identifier from a `BearDog` Ed25519 signing key. Uses the multicodec Ed25519 prefix (`0xed01`) + 32-byte public key, base58btc-encoded with `z` multibase prefix.

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "crypto.did_from_key",
  "params": {
    "key_id": "default_signing_key",
    "purpose": "general"
  },
  "id": 1
}
```

| Param | Required | Default | Description |
|-------|----------|---------|-------------|
| `key_id` | No | `"default_signing_key"` | Key identifier for deterministic derivation |
| `purpose` | No | `"general"` | Purpose qualifier for key derivation context |

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "did": "did:key:z6MkhaXg...",
    "public_key": "base64_encoded_public_key_32_bytes",
    "algorithm": "Ed25519",
    "key_id": "default_signing_key"
  },
  "id": 1
}
```

**Cross-primal signing workflow (RP-5 clarification)**:

For workflows like RootPulse commit signing or LoamSpine entry signing:

1. Orchestrator calls `crypto.did_from_key` to obtain the `committer` DID
2. Orchestrator calls `crypto.sign` with entry/commit bytes base64-encoded in `message`
3. Orchestrator passes `signature` and `did` to LoamSpine's `entry.append` / `session.commit`

`BearDog` signs raw bytes and has no knowledge of LoamSpine entry formats. The orchestrator (biomeOS graph or the calling primal) is responsible for serializing structured data into bytes for signing.

---

### **ChaCha20-Poly1305 Encryption**

**Method**: `crypto.chacha20_poly1305_encrypt`

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "crypto.chacha20_poly1305_encrypt",
  "params": {
    "key": "hex_encoded_key_32_bytes",
    "plaintext": "base64_encoded_plaintext"
  },
  "id": 2
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "ciphertext": "base64_encoded_ciphertext",
    "nonce": "base64_encoded_nonce_12_bytes",
    "tag": "base64_encoded_tag_16_bytes"
  },
  "id": 2
}
```

**Performance**: ~500-800μs per 1KB

---

### **BLAKE3 Hashing**

**Method**: `crypto.blake3_hash`

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "crypto.blake3_hash",
  "params": {
    "data": "base64_encoded_data"
  },
  "id": 3
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "hash": "hex_encoded_hash_32_bytes"
  },
  "id": 3
}
```

**Performance**: ~300-500μs per 1KB

═══════════════════════════════════════════════════════════════════

## 🧬 **GENETIC CRYPTOGRAPHY**

### **Derive Lineage Key**

**Method**: `genetic.derive_lineage_key`

**Purpose**: Derive symmetric key from family lineage for encrypted communication

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "genetic.derive_lineage_key",
  "params": {
    "our_family_id": "family",
    "peer_family_id": "peer",
    "context": "session-id-12345",
    "lineage_seed": "base64_encoded_family_seed"
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "key": "base64_encoded_key_32_bytes",
    "method": "Blake3-Lineage-KDF",
    "quality_score": 0.8
  },
  "id": 1
}
```

**Performance**: ~500μs

---

### **Derive Lineage Beacon Key** (TRUE Dark Forest)

**Method**: `genetic.derive_lineage_beacon_key`

**Purpose**: Derive dedicated key for BirdSong beacons (pure noise, zero metadata)

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "genetic.derive_lineage_beacon_key",
  "params": {
    "lineage_seed": "base64_encoded_seed"
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "beacon_key": "hex_encoded_key_64_chars",
    "algorithm": "HKDF-SHA256+ChaCha20-Poly1305",
    "domain": "birdsong_beacon_v1",
    "key_size_bytes": 32,
    "deterministic": true,
    "purpose": "TRUE Dark Forest beacon encryption (zero metadata)"
  },
  "id": 1
}
```

**Security**:
- Domain-separated from other genetic keys
- Deterministic (same lineage = same key)
- All family members derive identical keys
- Enables pure noise beacons (indistinguishable from random)

**Performance**: ~100μs

---

### **Mix Entropy** (Three-Tier Hierarchy)

**Method**: `genetic.mix_entropy`

**Purpose**: Mix entropy from multiple tiers for enhanced security

**Tiers**:
1. **Tier 3**: Human Lived Experience (highest quality)
2. **Tier 2**: Human Supervised Machine
3. **Tier 1**: Store Bought Machine (default)

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "genetic.mix_entropy",
  "params": {
    "tier3_human": "base64_human_entropy",
    "tier2_supervised": "base64_supervised_entropy",
    "tier1_machine": null
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "entropy": "base64_encoded_mixed_32_bytes",
    "quality_score": 0.9,
    "tiers_used": 3
  },
  "id": 1
}
```

**Quality Scores**:
- Tier 1 only: 0.4
- Tier 1+2: 0.6
- Tier 1+2+3: 0.9-1.0

**Performance**: ~200μs

---

### **Generate Challenge** (Dark Forest Authentication)

**Method**: `genetic.generate_challenge`

**Purpose**: Generate cryptographic challenge for lineage verification

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "genetic.generate_challenge",
  "params": {
    "challenger_node_id": "usb_node1",
    "target_family_id": "pixel_tower"
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "nonce": "hex_encoded_nonce_32_bytes",
    "challenge_id": "uuid_v4",
    "challenger": "usb_node1",
    "target": "pixel_tower"
  },
  "id": 1
}
```

**Performance**: ~100μs

---

### **Respond to Challenge**

**Method**: `genetic.respond_to_challenge`

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "genetic.respond_to_challenge",
  "params": {
    "nonce": "hex_encoded_nonce",
    "our_family_seed_path": "/path/to/.family.seed",
    "our_node_id": "pixel_node1"
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "response": "hex_encoded_hmac_sha512",
    "lineage_proof": "base64_encoded_proof",
    "seed_hash_prefix": "hex_16_bytes",
    "responder_node_id": "pixel_node1"
  },
  "id": 1
}
```

**Performance**: ~500μs

═══════════════════════════════════════════════════════════════════

## 🔒 **TLS/HTTPS SUPPORT**

### **Derive Handshake Secrets**

**Method**: `tls.derive_secrets`

**Purpose**: HKDF-based key derivation for TLS 1.3 handshake

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "tls.derive_secrets",
  "params": {
    "shared_secret": "hex_encoded_ecdh_secret",
    "cipher_suite": "TLS_CHACHA20_POLY1305_SHA256",
    "hello_hash": "hex_encoded_sha256"
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "client_handshake_traffic_secret": "hex_encoded_32_bytes",
    "server_handshake_traffic_secret": "hex_encoded_32_bytes"
  },
  "id": 1
}
```

**Cipher Suites Supported**:
- `TLS_CHACHA20_POLY1305_SHA256`
- `TLS_AES_256_GCM_SHA384`
- `TLS_AES_128_GCM_SHA256`

**Performance**: ~200μs

═══════════════════════════════════════════════════════════════════

## 🔑 **PASSWORD HASHING**

### **Argon2id Hash** (OWASP Recommended)

**Method**: `crypto.argon2id_hash`

**Purpose**: Memory-hard password hashing (recommended for new systems)

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "crypto.argon2id_hash",
  "params": {
    "password": "base64_encoded_password",
    "memory_kb": 19456,
    "iterations": 2,
    "parallelism": 1
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "hash": "argon2id$v=19$m=19456,t=2,p=1$...",
    "algorithm": "argon2id",
    "version": 19
  },
  "id": 1
}
```

**Security**:
- Memory-hard (19MB default)
- Resistant to GPU/ASIC attacks
- OWASP recommended parameters

**Performance**: ~100-200ms (intentionally slow)

---

### **Argon2id Verify**

**Method**: `crypto.argon2id_verify`

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "crypto.argon2id_verify",
  "params": {
    "password": "base64_encoded_password",
    "hash": "argon2id$v=19$m=19456,t=2,p=1$..."
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "valid": true
  },
  "id": 1
}
```

**Security**: Constant-time comparison (timing-attack resistant)

═══════════════════════════════════════════════════════════════════

## 🗄️ **SECRET STORAGE**

### **Store Secret**

**Method**: `secrets.store`

**Purpose**: Encrypt and store a named secret using family-scoped key (HKDF-SHA256 + ChaCha20-Poly1305)

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "secrets.store",
  "params": {
    "name": "api_key_prod",
    "value": "base64_encoded_secret_value",
    "metadata": {"service": "payment-gateway"}
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "stored": true,
    "name": "api_key_prod",
    "encrypted_size_bytes": 128
  },
  "id": 1
}
```

**Security**: Per-secret encryption key derived via HKDF-SHA256 from family seed + secret name. Stored as ChaCha20-Poly1305 ciphertext. Only same-family nodes can decrypt.

---

### **Retrieve Secret**

**Method**: `secrets.retrieve`

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "secrets.retrieve",
  "params": {
    "name": "api_key_prod"
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "name": "api_key_prod",
    "value": "base64_encoded_decrypted_value",
    "metadata": {"service": "payment-gateway"}
  },
  "id": 1
}
```

---

### **List Secrets**

**Method**: `secrets.list`

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "secrets.list",
  "params": {},
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "secrets": ["api_key_prod", "db_password", "signing_key"],
    "count": 3
  },
  "id": 1
}
```

**Security**: Returns names only, never values.

---

### **Delete Secret**

**Method**: `secrets.delete`

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "secrets.delete",
  "params": {
    "name": "api_key_prod"
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "deleted": true,
    "name": "api_key_prod"
  },
  "id": 1
}
```

═══════════════════════════════════════════════════════════════════

## 🔦 **DARK FOREST BEACON**

### **Generate Beacon**

**Method**: `beacon.generate`

**Purpose**: Generate a beacon seed for Dark Forest discovery — pure noise, zero metadata leakage

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "beacon.generate",
  "params": {},
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "beacon_id": "hex_encoded_public_beacon_id",
    "generated": true
  },
  "id": 1
}
```

---

### **Encrypt Beacon**

**Method**: `beacon.encrypt`

**Purpose**: Encrypt payload with beacon seed — output indistinguishable from random noise

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "beacon.encrypt",
  "params": {
    "plaintext": "base64_encoded_payload"
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "ciphertext": "base64_encoded_noise",
    "beacon_id": "hex_encoded_beacon_id"
  },
  "id": 1
}
```

**Security**: Ciphertext is pure noise — no headers, no magic bytes, no structure.

---

### **Try Decrypt Beacon**

**Method**: `beacon.try_decrypt`

**Purpose**: Attempt to decrypt beacon with our seed. Returns null if not our beacon.

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "beacon.try_decrypt",
  "params": {
    "ciphertext": "base64_encoded_noise"
  },
  "id": 1
}
```

**Response** (success):
```json
{
  "jsonrpc": "2.0",
  "result": {
    "decrypted": true,
    "plaintext": "base64_encoded_payload"
  },
  "id": 1
}
```

**Response** (not our beacon):
```json
{
  "jsonrpc": "2.0",
  "result": {
    "decrypted": false,
    "plaintext": null
  },
  "id": 1
}
```

═══════════════════════════════════════════════════════════════════

