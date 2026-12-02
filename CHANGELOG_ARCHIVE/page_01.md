<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Changelog

All notable changes to the BearDog security platform will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### July 25, 2026 -- Wave 151d: Publication Readiness Pen Test + Security Hardening

#### Security Hardening (CRITICAL → RESOLVED)
- **Error sanitization layer**: `HandlerError::into_json_rpc_error()` now strips filesystem paths and OS error details from JSON-RPC responses via `sanitize_error_message()`; full errors logged server-side via `tracing::error!`
- **TCP BTSP error leakage**: Parse errors and business errors no longer forward raw `BearDogError` text to wire clients
- **`capability.call` → Protected**: Removed from `PUBLIC_METHODS` — callers now require valid auth token to invoke capability routing (prevents auth bypass on re-dispatch to crypto/signing methods)
- **Token scope restriction**: `auth.issue_ionic` / `auth.issue_session` default scope changed from `["*"]` (wildcard) to `[]` (empty) — callers must explicitly request scopes
- **BTSP cipher floor on initial handshake**: Server now enforces `BEARDOG_BTSP_CIPHER_FLOOR` during the Phase 2 binary handshake, not only on re-negotiation — prevents client-initiated downgrade to `null` or `hmac_plain`
- Added `BtspCipher::rank()` method for consistent cipher strength comparison

#### Android Target Compile Fixes (eastGate readiness)
- Fixed `android_keystore.rs`: replaced `whoami` crate reference with env-based hostname fallback; added `tracing::warn!` import
- Fixed `android_strongbox/core/unified.rs`: corrected `HashMap` → `BTreeMap` for `ProviderHealth.details`, `ResourceUsage.disk_io`, and `ProviderMetrics.performance` fields

#### Pen Test Summary
- 3 CRITICAL findings (error info leakage, `capability.call` auth bypass, wildcard token minting) — all RESOLVED
- 4 HIGH findings documented (auth defaults, cipher downgrade, rate limits, BTSP strict default)
- Publication dependency audit completed (git dep, path versions, publish guards documented)
- 13,974+ tests, 0 failures, 0 clippy warnings

### July 25, 2026 -- Wave 151c: Spec Audit + Env Wiring + DNS Bug Fix

#### Spec Status Corrections (7 specs)
- **ZERO_HARDCODING_SPECIFICATION**: `ACTIVE MANDATE (307 remaining)` → `ACHIEVED (0 in production)`
- **PRODUCTION_READINESS_SPECIFICATION**: Updated metrics to 231 methods / 25 crates / 13,973+ tests
- **NODE_REGISTRY_MODERNIZATION_ROADMAP**: `CRITICAL / Ready` → `DEFERRED / DORMANT` (crate workspace-excluded)
- **PURE_RUST_ZERO_DEPENDENCY_ROADMAP**: `ROADMAP ACTIVE` → `CRYPTO MILESTONE ACHIEVED (Wave 145)`
- **UNIVERSAL_HSM_ENTROPY_ORCHESTRATION**: `IN PROGRESS` → `PHASE 1 SHIPPED`; iOS/Android marked as stubs
- **KEY_ROTATION_AND_LIFECYCLE**: `IMPLEMENTATION SPEC` → `PARTIAL` (types/tests exist, daemon not shipped)
- **BEARDOG_SCOPE_AND_BOUNDARIES**: Updated metrics from 100→231 methods, 14,784→13,973+ tests

#### Bug Fix
- **`dns_timeout_seconds` was mapped to `DEFAULT_POOL_SIZE` (10)** instead of DNS timeout constant (5s) — fixed `TimeoutConfiguration::with_defaults()` and `from_env_provider()` to use `DEFAULT_DNS_TIMEOUT_SECS` and read `BEARDOG_DNS_RESOLUTION_TIMEOUT_SECS`

#### Env Wiring (3 structs, 1 new key)
- **`HumanEntropyConfig`**: Wired `BEARDOG_ENTROPY_COLLECTION_TIMEOUT_MS` (new env key; default 5000ms)
- **`OperationRouterConfig`**: Added `from_env()` reading `BEARDOG_HSM_OPERATION_TIMEOUT_SECS` + `BEARDOG_HSM_MAX_RETRIES`
- **`UniversalHsmConfig`**: Added `from_env()` reading `BEARDOG_HSM_OPERATION_TIMEOUT_SECS` + `BEARDOG_HSM_MAX_RETRIES` + `BEARDOG_HSM_HEALTH_CHECK_INTERVAL_SECS`

### July 25, 2026 -- Wave 151b: Deep Debt Sweep — Smart Refactoring + Hardcoding Evolution

#### Smart File Decomposition
- **`enrollment.rs` (1061L → 7 modules)**: Decomposed into `mod.rs`, `handler.rs` (202L), `crypto.rs` (57L), `config.rs` (54L), `lineage.rs` (58L), `replay_cache.rs` (48L), `tests.rs` (613L) — logical separation by concern, not arbitrary splitting
- **`lineage_proof.rs` (877L → 399L + 480L tests)**: Extracted 480 lines of test code to `lineage_proof_tests.rs` via `#[path]` attribute
- All production files now under 400 lines; no production `.rs` file exceeds 800 lines

#### Hardcoding → Capability-Based Evolution
- **mDNS interface**: Replaced hardcoded `"eth0"` with `BEARDOG_MDNS_INTERFACE` env var (default: empty = all interfaces); added `BEARDOG_MDNS_SERVICE_TYPE` wiring to existing discovery env key
- **`/tmp/` paths**: Evolved hardcoded `/tmp` fallbacks to `std::env::temp_dir()` in Linux Secret Service backend (HOME fallback + non-Linux stub path)
- **`reject()` helper**: Reduced 6× repeated `EnrollmentVerifyResponse` rejection boilerplate to single function call

#### Code Quality
- Resolved all `redundant_pub_crate` clippy warnings in new enrollment submodules
- Zero clippy warnings, zero test failures, 13,973+ tests passing

### July 25, 2026 -- Wave 151a: BTSP on Local UDS (Defense-in-Depth)

#### Defense-in-Depth UDS Enforcement (P2 → SHIPPED)
- **`BEARDOG_UDS_REQUIRE_BTSP=1`**: disables the first-byte `{` bypass on family-scoped sockets — all connections must complete a BTSP handshake (binary or JSON-line `ClientHello`)
- Plain JSON-RPC on the family socket is rejected with error code `-32600` and guidance to use BTSP or the health socket
- JSON-line BTSP `ClientHello` (`{"protocol":"btsp",...}`) remains the allowed `{`-prefixed entry point
- Health socket (`beardog-default.sock`) unaffected — stays plaintext for monitoring
- `capabilities.list` and `discover_capabilities` now advertise `btsp_strict`, `cleartext_available`, and mode-appropriate `cleartext_methods`
- Shared P2 item with songBird (songBird needs to send JSON-line ClientHello when strict mode is active)

### July 25, 2026 -- Wave 150x: Bond-Type Cipher Awareness + Backpressure Signaling

#### Bond-Type Cipher Awareness (P2 → SHIPPED)
- **`BtspBondType` enum**: `Covalent` (same-family, intra-mesh) / `Ionic` (cross-family, contract) — drives per-type cipher floor selection
- **Per-type cipher floors**: `BEARDOG_BTSP_CIPHER_FLOOR_COVALENT` and `BEARDOG_BTSP_CIPHER_FLOOR_IONIC` env keys — override the global floor per bond type
- **Wire contract**: `SessionNegotiateParams` and `btsp.negotiate` accept optional `bond_type` field (defaults to `covalent` — backward compatible)
- `select_best_cipher_for_bond()` and `load_cipher_floor_for_bond()` replace the flat floor logic
- 6 new tests: covalent default, ionic lowered floor, ionic fallback to global, covalent enforces strong, bond type default, serde roundtrip

#### UDS Backpressure Signaling (P2 → SHIPPED)
- **Explicit saturation error**: when all UDS connection slots are in use, callers receive a JSON-RPC error (`-32003`, "Server saturated") with `retry_after_ms` and `max_connections` hints instead of hanging indefinitely
- Semaphore acquisition changed from blocking to `tokio::time::timeout(100ms)` — brief grace period before rejection
- Mirrors the BTSP rejection pattern (send structured error, then close)

### July 25, 2026 -- Wave 150x: Two-Layer Genetic Enrollment (Mito + Nuclear)

#### Nuclear Lineage Distance in Enrollment
- **Two-layer genetic model**: `enrollment.verify` now implements a dual-DNA verification model:
  - **Mitochondrial gate** (HMAC/family seed): "can you hear the birdsong?" — prerequisite, same family
  - **Nuclear lineage distance** (optional `lineage_proof`): "how close are you in the tree?" — trust tier
- **`genetic_distance()`**: new function in `LineageProofManager` computes tree distance between two nodes using common ancestor depth: `depth(A) + depth(B) − 2 × depth(common_ancestor(A, B))`
- **`GeneticEnrollmentTier`** enum: `Identity` (0), `Kin` (1), `Sibling` (2), `Extended` (3-4), `Distant` (5+) — with `auto_enroll()` predicate and `wire_name()` for JSON
- **Wire contract evolution**: `EnrollmentVerifyParams` gains optional `lineage_proof` (chain_id, path, generation); `EnrollmentVerifyResponse` gains `enrollment_tier` and `genetic_distance` (both omitted when no proof provided — backward compatible)
- 6 new enrollment tests: lineage proof with tier, without proof omits tier, sibling distance, deep enrollee, distant enrollee, self-enrollment
- 13 new genetics tests: distance (self, parent-child, siblings, cousins, nonexistent), tier classification (identity, kin, sibling, extended, distant), tier ordering, auto_enroll, wire names

### July 24, 2026 -- Wave 150x: Enrollment Seed Rotation via Genetic HKDF

#### Enrollment Seed Rotation (P2 → SHIPPED)
- **HKDF-derived enrollment keys**: `enrollment.verify` now derives HMAC keys through the genetic HKDF hierarchy rather than using raw `FAMILY_SEED` bytes — same pattern as `LineageKeyDerivation`
- **Derivation**: `enrollment_key(gen) = HKDF-SHA256(ikm=FAMILY_SEED, salt=FAMILY_ID, info="enrollment-v{gen}")`
- **Generation-aware proofs**: HMAC message now includes `seed_generation` field: `node_id|public_key|timestamp|generation`
- **Grace-period dual verification**: during rotation, verifier accepts current generation N **and** previous N−1
- **`BEARDOG_ENROLLMENT_SEED_GENERATION`** env key: sets current generation (default 0); bump to rotate
- **Wire contract**: `EnrollmentVerifyParams` gains `seed_generation` (default 0, backward compatible); `EnrollmentVerifyResponse` gains `verified_generation`
- 7 new tests: gen0/gen1 verification, grace period, stale gen rejection, cross-gen without grace, deterministic derivation, generation variation

#### `BirdSong` Generation Wiring
- `BirdSongEncryption` now tracks `current_generation` via `AtomicU32`; `encrypt()` uses it instead of hardcoded 0
- `BirdSongBroadcast` gains `generation` field (serde-defaulted for backward compat); `decrypt()` reads generation from broadcast metadata
- `advance_generation()` and `generation()` accessors for rotation orchestration

### July 24, 2026 -- Wave 150x: Cipher Floor + Deep Debt Sweep

#### Cipher Floor Enforcement (P1)
- **BTSP cipher floor**: `BEARDOG_BTSP_CIPHER_FLOOR` env (default `chacha20-poly1305`) enforces minimum cipher strength in `btsp.negotiate` and `btsp.server.negotiate`
- Negotiation rejects ciphers below the configured floor; skunkBat enforces its own floor on the defense side
- Cipher ranking: `chacha20-poly1305` (3) > `hmac-plain` (2) > `null` (1)

#### `crypto.hash.blake3` Capability (P2)
- Dot-separated semantic alias wired for songBird crypto delegation
- Registered in method list, hashing router, capabilities, cost estimates, cleartext allowlist, neural registration, `discover_capabilities`
- 109 crypto methods registered (was 108)

#### Deep Debt Sweep
- **iOS hardcoding removed**: `"biomeos"` string literal → `ipc_layout::resolve_biomeos_ipc_subdir_from_optional(None)` for socket dirs and XPC service IDs
- **Gateway host configurable**: `BEARDOG_GATEWAY_UPSTREAM_HOST` env (default `127.0.0.1`); env keys centralized in `beardog-config`
- **HSM probe ports configurable**: `BEARDOG_HSM_DISCOVERY_PORTS` (comma-separated) replaces hardcoded `[1792, 7000, 9000, 443]`
- **riboCipher wired**: `handle_ribocipher_signal` now dispatched from UDS connection handler; detects signal bytes (0xEC/0xED/0xEE) before BTSP handshake fallback
- **Integration API docs**: clarified as secondary REST→UDS bridge

#### Deep Debt Audit Findings (all clean)
- 0 production files >800 LOC; 6 `unsafe` blocks (Windows DPAPI FFI, irreducible); 0 peer-primal hardcoding violations; 0 `todo!()`/`unimplemented!()`; `ring` not in dependency graph; 24 clippy suppressions all justified

### July 24, 2026 -- Wave 150x: Security Hardening (Pen Test Response)

#### Enrollment Replay Protection + Timestamp Window
- **Timestamp validity window**: `enrollment.verify` now rejects proofs whose timestamp drifts more than ±300 seconds from wall clock (configurable via `BEARDOG_ENROLLMENT_TIMESTAMP_WINDOW`)
- **Replay tracking**: verified proofs are cached by BLAKE3 digest; resubmission within the window is rejected with `"replay rejected"` reason
- `ReplayCache` with bounded capacity (10K entries) and self-pruning expired entries
- 8 new tests: window acceptance/rejection (past/future), replay detection, cache independence

#### UDS Connection Cap + Backpressure
- **Semaphore-based connection cap** on Unix socket server (default 512, configurable via `BEARDOG_UDS_MAX_CONNECTIONS`)
- Backpressure: at capacity, new connections queue on the semaphore rather than being dropped — callers experience latency, not errors
- Permit released automatically when connection handler completes

#### Env Keys
- `BEARDOG_ENROLLMENT_TIMESTAMP_WINDOW` — enrollment proof timestamp validity (seconds, default 300)
- `BEARDOG_UDS_MAX_CONNECTIONS` — max concurrent UDS connections (default 512)

### July 22, 2026 -- Wave 150u: Deep Evolution + Tower Atomic Alignment

#### Deep Debt Evolution
- **Dependency cleanup**: Updated yanked `spin` (0.9.8→0.9.9) and `crypto-bigint` (0.7.3→0.7.5); removed dead `ed448-goldilocks` dependency (handlers are stubs, crate unused)
- **Gateway hardcoding removed**: `gateway.rs` no longer hardcodes port 7780 — requires explicit `BEARDOG_GATEWAY_UPSTREAM` or `BEARDOG_GATEWAY_UPSTREAM_PORT` env var (primal isolation)
- **PerformanceAnalyzer evolved**: No-op placeholder → real statistical analysis (min/max/mean/stddev, anomaly detection with configurable threshold); wired into `AdvancedMetricsSystem` to emit `AnomalyDetected` events
- **Clone reduction**: `key_management/store.rs` — reduced redundant `key_id.clone()` calls in `generate_signing_key`, `generate_symmetric_key`, `import_signing_key`
- **DPAPI safety documented**: Windows DPAPI unsafe FFI blocks annotated with safety invariants for `CryptProtectData`/`CryptUnprotectData`
- **enrollment.verify wire contract aligned**: Params updated from `{node_id, family_id, enrollment_data, enrollment_proof}` to songBird format `{node_id, public_key, timestamp, proof}`; response `{verified, reason?}`; HMAC keyed by `FAMILY_SEED` from env
- **BTSP method count updated**: 37→38 methods (added `enrollment.verify`)

#### Crypto Throughput Benchmark (Wave 150u — Tower Atomic Parity P2)
- New `crypto_throughput` criterion benchmark in `benchmarks/benches/crypto_throughput.rs`
- Measures real encrypt/decrypt throughput for parity assessment vs WireGuard
- ChaCha20-Poly1305 (encrypt, decrypt, roundtrip) at 64B–1MB payloads
- AES-256-GCM (encrypt, decrypt) at 64B–1MB for comparison
- Ed25519 sign/verify, X25519 DH, HKDF-SHA256 derivation, HMAC-SHA256
- Run: `cargo bench --bench crypto_throughput -p benchmarks`

### July 22, 2026 -- Wave 150u: Android Keystore + enrollment.verify

#### Android Keystore CredentialStore Backend (Wave 150u)
- **`AndroidKeystoreCredentialStore`**: `CredentialStore` trait impl — master key in TEE/StrongBox, file vault encryption (ChaCha20-Poly1305 + HKDF), `#[cfg(target_os = "android")]` gated
- **`CredentialStoreBackend::AndroidKeystore`** variant in Silicon Atheism enum dispatch
- Reports unavailable on non-Android platforms (same pattern as Windows DPAPI, Linux SecretService)
- eastGate handoff updated with CredentialStore validation checklist (13 checks across HSM + secrets layers)

#### `enrollment.verify` Endpoint (Wave 150u — Tower Atomic Parity)
- New `enrollment.verify` JSON-RPC method on BTSP handler — verifies HMAC-SHA256 proofs from `mesh.enroll`
- Wire contract aligned to songBird convergence brief: `{node_id, public_key, timestamp, proof}` params, `{verified, reason?}` response
- HMAC message: `node_id || "|" || public_key || "|" || timestamp`, keyed by `FAMILY_SEED` from env
- Constant-time comparison via `subtle::ConstantTimeEq`
- 6 tests (HMAC determinism, message format, valid/invalid proof, missing seed)

#### Crypto Throughput Benchmark (Wave 150u — Tower Atomic Parity P2)
- New `crypto_throughput` criterion benchmark in `benchmarks/benches/crypto_throughput.rs`
- Measures real encrypt/decrypt throughput for parity assessment vs WireGuard
- ChaCha20-Poly1305 (encrypt, decrypt, roundtrip) at 64B–1MB payloads
- AES-256-GCM (encrypt, decrypt) at 64B–1MB for comparison
- Ed25519 sign/verify, X25519 DH, HKDF-SHA256 derivation, HMAC-SHA256
- Run: `cargo bench --bench crypto_throughput -p benchmarks`

### July 21, 2026 -- Wave 150t: CredentialStore Trait + Cleanup

#### CredentialStore Trait (Wave 150t)
- **`CredentialStore` trait** defined in `beardog-traits::unified::storage` — `store`, `retrieve`, `list`, `delete` async methods with `SecretMetadata` timestamps
- **`InMemoryCredentialStore`** — volatile backend for dev/test (parking_lot `RwLock`)
- **`FileVaultCredentialStore`** — persistent encrypted backend (ChaCha20-Poly1305 + HKDF-SHA256, atomic writes)
- **`CredentialStoreBackend`** enum dispatch (Silicon Atheism pattern: `InMemory` | `FileVault`)
- **`SecretsHandler` rewired** — now uses `CredentialStoreBackend` for underlying storage while retaining family-scoped HKDF encryption/decryption
- Cross-primal alignment: trait surface designed for `squirrel` `SecurityProvider` delegation

#### Documentation + Infra Cleanup (Wave 150t)
- Root docs refreshed to Wave 150t (README, STATUS, CHANGELOG, ROADMAP)
- `STATUS.md` trimmed — historical wave log (Waves 5–127) moved to CHANGELOG fossil record; STATUS now shows only recent ~10 waves
- `infra/wateringHole/` handoffs updated with current platform status
- Squirrel CredentialStore integration handoff added
- `cargo clean` reclaimed 36.5G

### July 18, 2026 -- Wave 149b: HSM Platform Backend Abstraction + Crypto Handoff

#### HSM Platform Backend Abstraction (Wave 145a)
- **`WindowsDpapiHsm`**: `#[cfg(windows)]` gated — DPAPI `CryptProtectData`/`CryptUnprotectData` key wrapping, AES-256-GCM encrypt/decrypt, HMAC sign/verify, blob storage in `%LOCALAPPDATA%/beardog/keys/`
- **`LinuxSecretServiceHsm`**: `#[cfg(target_os = "linux")]` gated — HKDF-derived master key, AES-256-GCM at-rest encryption, XDG-compliant storage, D-Bus probe for `org.freedesktop.secrets`
- **`HsmProviderType`** extended with `WindowsDpapi` + `LinuxSecretService` variants (serde + Display + tests)
- **`HsmKeyProviderBackend`** enum dispatch extended with both new platform variants across all 10 match arms
- **`HsmProviderRegistry::discover()`** auto-probes and registers platform backends behind `is_available()` gates
- 15 new tests: unit, dispatch integration, registry auto-discovery, full key lifecycle end-to-end

#### Phase 2 Transport: raw UDS → TransportEndpoint (Wave 145a)
- 9 production sites across 5 crates refactored to use `connect_raw()`/`connect_transport()` via `TransportEndpoint`
- Shipped `connect_raw()` in `beardog-ipc/isomorphic.rs` for protocol-prefix-free transport dispatch
- Phase 2 transport: 14/14 complete across ecosystem

#### Crypto JSON-RPC Handoff (Wave 149b)
- Created `specs/current/integration/CRYPTO_JSONRPC_HANDOFF_WAVE149b.md` — full method signatures, param/return shapes, semantic aliases, cross-primal namespace, esotericWebb integration pattern

### July 16, 2026 -- Wave 144a: Deep Evolution + Debris Cleanup

#### Test Extraction Wave 4 (963 LOC from 4 production modules)
- `purpose_key.rs` 747→421L, `load_balancing.rs` 776→458L, `authentication.rs` 760→585L, `key_delegate.rs` 736→543L

#### Orphan Test File Cleanup (3,595 dead LOC removed)
- Deleted 11 orphan `_tests.rs` files from incomplete Wave 142b subagent work — several contained corruption artifacts from the 815 GiB file incident
- Canonical tests remain inline in source files

#### Production Mock Elimination
- **`witness.rs`**: Removed `cfg!(test)` production bypass — tests now use real Ed25519 signatures via deterministic `SigningKey` instead of all-zero mock keys
- **`paths.rs`**: Removed 4x `cfg!(test)` temp-dir overrides — path resolution now purely platform-aware
- **`safe_native_wrapper.rs`**: Removed misleading "mock" comment

#### Dependency Cleanup
- **Removed workspace `libc` dependency** — no crate uses it since `beardog-hid` libc removal in Wave 141b

#### Audit Results (all clean)
- Zero files >800L, zero unsafe code, zero external C deps, zero `cfg!(test)` in production, zero `#[allow(clippy::)]` in production, zero `#[allow(dead_code)]` in production, zero mocks in production paths, zero `todo!()`/`unimplemented!()`

### July 16, 2026 -- Wave 142b: Zero-C Compliance + Deep Evolution

#### Zero-C Compliance
- **Removed `libc` from `beardog-hid`** — replaced `libc::O_NONBLOCK` with inline Linux ABI constant (`0o4000`); bearDog now has zero C library dependencies across all crates

#### BTreeMap Batch 4+5 (deterministic serialization)
- **Batch 4 (Wave 141b)**: 61 HashMap fields → BTreeMap across 8 highest-density production files (decision_engine, other_traits, ecosystem_membership, configuration, ai_first_responses, universal_adapter, monitoring_config, zero_cost)
- **Batch 5 (Wave 142b)**: 25+ HashMap fields → BTreeMap across 5 files (base_traits, security_traits, monitoring/types, advanced security config) + downstream consumer fixes in 9 test/production files

#### Test Extraction Wave 2+3 (~4,200 LOC from production files)
- **Wave 2**: entropy_hierarchy 527L, android 526L, performance 465L, ml_engine 427L, capability_routing 396L
- **Wave 3**: sources 397L, requirements 369L, persistence 368L, verification 364L

#### Module Split
- **`metrics.rs` (763 LOC)** → `metrics/{mod,types,collection,analysis,storage_export}.rs` — zero-test pure type split

#### Lint Hygiene
- **`allow(dead_code)` → `expect(dead_code)`** in `solo_v2/provider.rs` (last production instance)

#### Infrastructure
- **Removed 815 GiB corrupted `ipc_server_tests.rs`** (subagent write failure)
- **Cleaned 2.2 GiB orphaned `tmp_pack_*`** from `.git/objects/pack/`

### July 15, 2026 -- Wave 141a: Cross-Architecture Adoption + Deep Evolution

#### Cross-Platform Transport (per-primal handoff from eastGate overwatch)
- **`beardog-tower-atomic` cross-arch** — `IpcStream` enum replaces direct `UnixStream`; `#[cfg(unix)]` guards on UDS paths; new `connect_tcp()` for Windows; `connect_endpoint()` now supports `TransportEndpoint::Tcp`; `cargo check --target x86_64-pc-windows-gnu` passes
- **TCP integration test** — new `test_connect_to_mock_primal_tcp` validates cross-platform IPC path

#### Sovereignty Hardening
- **Removed hardcoded `songBird`** from production gatehouse log (P0 sovereignty violation)
- **Scrubbed cross-primal name references** in 7 files: `auth_event_bus.rs`, `capability_call.rs`, `btsp/session.rs`, `btsp/rpc.rs`, `btsp/transport.rs`, `handlers/mod.rs`

#### BTreeMap Batch 3 (deterministic serialization)
- **54 HashMap fields → BTreeMap** across 31 production files for deterministic IPC/wire serialization (self_discovery, services, metrics, health, threat intel, coordination, monitoring, capabilities, compliance, auth, genetics, HSM audit) + 14 test files updated
- Added `PartialOrd, Ord` to `ComplianceStandard` for BTreeMap key ordering

#### Test Extraction (1,157 LOC from production files)
- **`api_server/mod.rs` → `api_server_tests.rs`** (368 LOC)
- **`client/lib.rs` → `lib_tests.rs`** (298 LOC)
- **`auth/ecosystem.rs` → `ecosystem_tests.rs`** (270 LOC)
- **`discovery/mdns.rs` → `mdns_tests.rs`** (221 LOC)

#### Lint Hygiene
- **`allow(dead_code)` → `expect(dead_code)`** in `infrastructure.rs`, `session.rs`, `hsm_management.rs`
- **`allow(clippy::*)` → `expect(clippy::*)`** in `hsm_key_provider_backend.rs`, `capabilities.rs`
- Removed stale dead-code suppression from `infrastructure.rs` (no longer needed after BTreeMap migration)

### July 12, 2026 -- Waves 138b–139b: FIDO2 Ceremony + Wire Type Hardening

#### FIDO2/CTAP2 (Wave 138b)
- **P0 `HIDRAW-REPORT-ID`** — prepend `0x00` to Linux hidraw writes for unnumbered reports
- **P1 `HID-BLOCKING-IO`** — `std::fs::File` + `spawn_blocking` replaces incorrect `tokio::fs::File` for device I/O; `libc` dependency removed
- **FIDO2 IPC handler split** — monolithic 897L `fido2.rs` → 8 focused modules (`mod`, `discover`, `register`, `authenticate`, `entropy`, `ceremony`, `helpers`, `tests`)
- **DRY `encode_client_pin_cmd`** — shared CBOR command builder in `client_pin.rs`
- **Named constants** — `CTAPHID_BROADCAST_CID`, `CTAPHID_MAX_MESSAGE_SIZE`, etc. in `hid_transport.rs`
- **PIN error fix** — `0x2C` no longer misclassified as `PIN_NOT_SET` (`0x35`)

#### Wire Type Hardening (Wave 139a–139b)
- **BTreeMap batches 1–2** — 61 HashMap fields → BTreeMap across 15 production files
- **Orphan cleanup** — deleted broken `consensus.rs`, removed deprecated `BiomeOSPaths` alias and `STORAGE_BACKEND_AVAILABLE` constant
- **Test extraction** — `primitives.rs` → `primitives_tests.rs` (200 LOC)

### July 9, 2026 -- Wave 134d: Upstream Regression Fixes + Test Restoration

#### P0 — Gateway Bind Error Silencing (upstream regression from 579bc77)
- **`start_https_gateway` pattern** — upstream `BUILD-DIV-02` fix consolidated `bind_https_listener` + `serve_https_gateway` into a single function spawned via `tokio::spawn`, silencing bind failures (`:443` port in use, insufficient privileges); restored eager bind via `bind_gateway_listener` + `start_https_gateway` that returns `JoinHandle` after successful bind, propagating errors at startup

#### Test Restoration (8 tests restored)
- **3 ACME integration tests** — `serve_redirects_http_to_https`, `serve_returns_acme_challenge_token`, `serve_returns_400_for_missing_host` restored to `challenge.rs` (removed by upstream 579bc77)
- **2 gateway bind tests** — `bind_gateway_listener_succeeds_on_free_port`, `bind_gateway_listener_fails_on_occupied_port` adapted from removed `bind_https_listener` tests

#### Clippy
- **`doc_markdown` fix** — backticks added to `BEARDOG_TLS_MODE`, `:443`, `:80` in `ENV_GATEHOUSE_MODE` doc comment (introduced by upstream 579bc77)

### July 8, 2026 -- Wave 134a: DRY + BUILD-DIV-01 Gate

#### DRY Refactor
- **`connection_handlers.rs` (705L → 655L)** — extracted `dispatch_by_protocol` helper from `handle_ribocipher_signal`; `SIGNAL_CLEAR` and `SIGNAL_MITO` branches were near-identical (~65 lines each); now both delegate to a shared dispatch method parameterized by `tier_label`

#### BUILD-DIV-01 Prevention
- **Pre-push git hook** — `.githooks/pre-push` enforces `cargo check --all-targets` before any push; catches used-but-unimplemented methods, missing test deps, and bench errors at the developer gate; bypassable with `--no-verify` for emergency pushes

### July 8, 2026 -- Wave 133h: Deep Debt — Module Splits + DRY + Deterministic Iteration

#### Bug Fix
- **`dns_http_discovery_default_and_trait_methods` test fixed** — pre-existing failure in `beardog-types` Wave 18 test; `discover_by_capability` now correctly returns `Err(BackendUnavailable)` since DNS SRV resolver is a stub in the types crate; test assertion updated to match

#### Module Splits (oversized file reduction)
- **`graph_security/audit.rs` (798L) → 3 files** — `audit/mod.rs` (306L) orchestrator + data fetchers, `audit/chain_of_custody.rs` (277L) Ed25519 signature verification, `audit/scoring.rs` (199L) trust scoring + risk assessment + warning generation
- **`modes/server.rs` (761L) → 2 files** — `server/mod.rs` (337L) run lifecycle + banner + shutdown, `server/registration.rs` (423L) Neural API + IPC registry + discovery registration
- **`crypto_handlers_rsa.rs` (728L → 370L)** — DRY refactor: extracted `parse_sign_request`, `parse_verify_request`, `build_sign_response` shared helpers; each PKCS#1/PSS handler reduced to thin delegation
- **`unix_socket_ipc/server.rs` (690L → 551L)** — moved `route_jsonrpc` and `handle_one_jsonrpc_request_universal` to `connection_handlers.rs` where they logically belong with other protocol handlers

#### Deterministic Iteration
- **`HashMap` → `BTreeMap`** in `key_rotation_manager.rs` and `memory_key_manager/mod.rs` — key listing APIs now return deterministic sorted order; no new dependencies

### July 7, 2026 -- Wave 133e: Gatehouse Production Hardening

#### P0 — Bind Failure Surfacing
- **`:443` bind errors now fatal** — split `serve_https_gateway` into `bind_https_listener` (returns `Result`) + `serve_https_gateway` (infallible accept loop); bind failures surface at startup instead of vanishing in `tokio::spawn`

#### P0 — Shadow Metrics Wired
- **`ShadowMetricsCollector` live in gateway** — sovereign request latency/errors recorded per-connection in `serve_https_gateway`; TLS handshake and upstream connect failures tracked; `run_parity_loop` spawned automatically when gatehouse activates; enables automated 7-day parity gate for 134b Caddy→bearDog cutover

#### P1 — `BindMode::Auto` Socket Path Divergence Fixed
- **Platform-aware detection centralized** — `resolve_server_socket_path` in `transport.rs` now mirrors the Android auto-detection logic from `handle_server` (`cfg!(target_os = "android")` + `ANDROID_ROOT`/`ANDROID_DATA` env vars); previously, `Auto` in `mod.rs` selected abstract sockets on Android but `transport.rs` returned a filesystem path

#### Test Coverage (8 new tests → 44 `beardog-acme`, 416 `beardog-cli`)
- **HTTP→HTTPS redirect test** — synthetic HTTP request to `Http01Solver::serve()`, asserts 301 + `Location: https://`
- **ACME challenge response test** — registered token returns 200 with correct key authorization
- **400 Bad Request test** — non-challenge request without Host header returns 400
- **`bind_https_listener` tests** — verifies successful bind on port 0 and failure on occupied port
- **`needs_renewal` tests (5)** — fresh cert (90d), expiring cert (10d), garbage PEM, empty PEM, outside threshold (60d); certs generated via `p256`/`x509-cert` (no `ring`)

#### Hygiene
- **Stale comment fixed** — `rustls_provider.rs` doc updated to reflect self-healing provider install (no longer dev-dependency pattern)
- **Unused re-export removed** — `acme.rs` no longer re-exports `serve_https_gateway` (imported directly from `gateway`)

### July 4, 2026 -- Wave 132c: Tower HTTP Gateway — ACME TLS Front

#### ACME Gateway (P1 — sovereign HTTPS)
- **HTTPS gateway on :443** — new `gateway.rs` module in `beardog-cli`; TLS-terminating reverse proxy using `HotReloadAcceptor`; bidirectional TCP forwarding to upstream (songBird `http.proxy` by default)
- **HTTP-01 solver spawn** — `Http01Solver::serve()` now spawned as background task in ACME supervisor; unblocks all Let's Encrypt domain validation
- **HotReloadAcceptor wired** — `create_hot_reload_pair()` bootstrapped from cert store on startup; atomic cert swap on renewal via `reload_after_issuance()` hook
- **Full ACME supervisor** — `start_acme_gateway()` replaces old `spawn_acme_renewal_daemon()`; orchestrates solver + initial issuance + hot-reload + renewal in single startup sequence
- **`issue_certificate()` public** — exposed for initial cert bootstrapping from gateway supervisor
- **`BEARDOG_GATEWAY_UPSTREAM` env key** — configurable upstream target (TCP `host:port` or `unix:/path`); default `127.0.0.1:7700` (songBird federation port)
- **Upstream proxy modes** — TCP and Unix domain socket forwarding with 502 Bad Gateway on upstream failure
- **Collapsible if fix** — `reload_after_issuance` uses let-chain pattern per Clippy

### July 4, 2026 -- Wave 131: BTSP Trust Issuer Exchange (P1)

#### Mesh Join Orchestration (P1 — blocks mesh auth)
- **`mesh_join` module** — new orchestrator in `beardog-tunnel/src/mesh_join.rs`; wraps `BtspTcpClient` → `auth.exchange_trust` → local registry registration in a single async call; returns `MeshJoinResult` with bidirectional confirmation
- **Registry persistence** — `TrustedIssuerRegistry::save_to_file()` / `load_from_file()` with JSON v1 format; `save_path()` resolves `$XDG_DATA_HOME/beardog/trusted_issuers.json`; DID/key binding validated on load
- **`exchange_trust` polish** — response now includes `local_family_id`; emits `KeyExchangeCompleted` event (in addition to `TrustIssuerRegistered`) for downstream mesh listeners
- **`BtspConnection::session_id()`** — new accessor for tracing/log correlation

#### E2E Integration Test
- **`mesh_join_e2e_over_tcp`** — real TCP + BTSP handshake + `auth.exchange_trust` dispatch + bidirectional registry assertion; proves two gates can exchange trust and populate registries via one `mesh_join` call (2,331 tunnel tests total)

### July 4, 2026 -- Wave 131b: Deep Evolution Sweep

#### Security Hardening (P0)
- **Android attestation fail-closed** — `StubAttestationTransport` and `AndroidJniAttestationTransport` now return `not_yet_available` instead of fake `Ok(())`; security-critical path no longer reports false success
- **TLS provider hardened** — workspace `rustls` now uses `custom-provider` feature; `beardog-acme` extracts `rustls_provider::ensure_installed()` for consistent CryptoProvider bootstrap; `beardog-tunnel` TLS acceptor installs provider explicitly

#### Type Deduplication (P0)
- **`SimpleHsmTier` unified** — removed duplicate enum from `hsm/manager/config.rs`; canonical definition in `hsm/config.rs` now has `Serialize`/`Deserialize` + `as_str()` + `Display`; re-exports preserve backwards compatibility

#### Smart Refactoring (P1)
- **`trusted_issuer_registry.rs` (826L) → module directory** — split into `did.rs` (22L), `types.rs` (96L), `registry.rs` (189L), `persistence.rs` (129L), `verify.rs` (66L), `tests.rs` (322L); API unchanged, zero production files over 800L

#### Mock/Stub Evolution (P1)
- **`MdnsDiscovery::default()` no longer panics** — gracefully degrades to disabled state; `is_enabled()` accessor added
- **`get_discovered_services_count`** — no longer masks errors with `Ok(0)`; propagates properly, caller logs at `warn!`
- **HSM health monitor** — placeholder documented with `EVOLUTION` marker and debug tracing; cache timestamp refresh preserved
- **DNS SRV discovery** — `query_dns_srv` returns `BackendUnavailable` instead of silent empty `Vec`; callers no longer misled

#### Dynamic Primal Announce (P1)
- **`primal.announce` wired to `HandlerRegistry`** — new `primal_announce.rs` derives method names and capability domains from registered handlers at runtime instead of hardcoded static list; `beardog_announce_method_names()` deprecated
- **`UnixSocketIpcServer::handler_registry()`** — new accessor for runtime introspection

### July 4, 2026 -- Wave 128: Convergence Debt Sweep + Evolution Targets

#### Security Hardening (P0)
- **Simulated PQC gated** — `quantum_crypto` module now behind `#[cfg(any(test, feature = "pqc-simulation"))]`; random-byte "keys/signatures" no longer exposed in production builds unless explicitly opted in; `pqc_simulation_enabled()` helper added for runtime checks
- **PQC capability advertisement gated** — `QuantumCrypto` and `quantum_resistant` in `UniversalHsmConfig::high_security()` only included with `pqc-simulation` feature

#### Identity Resolution Fix (P0)
- **`resolve_primal_name()` precedence fixed** — now checks `BEARDOG_PRIMAL_NAME` → `PRIMAL_NAME` → `"beardog"` (was missing prefixed variant)
- **`IdentityHints::from_env()` fixed** — reads `BEARDOG_PRIMAL_NAME` first, matching family/node ID patterns
- **`get_primal_name_with()` fallback corrected** — uses `resolve_primal_name()` instead of `env!("CARGO_PKG_NAME")` (was returning `"beardog-tunnel"`)

#### Async I/O Migration (P0)
- **beardog-acme** — `store_cert`, `load_cert`, `save()` migrated from `std::fs` to `tokio::fs` (was blocking async runtime); callers in `issuance.rs`, `renewal.rs`, `hot_reload.rs` updated
- **beardog-monitoring** — `/proc/stat` and `/proc/meminfo` reads migrated to `tokio::fs::read_to_string`; `collect_cpu_usage`, `collect_memory_usage`, `collect_performance_metrics` now async
- **monitoring sentinel** — `performance_metrics.rs` async system metrics collection

#### Lock Evolution (P0–P1)
- **`std::sync::Mutex` → `parking_lot::Mutex`** — `system_metrics.rs` (CPU snapshots, window start), `metrics/performance.rs`, `metrics/security.rs`; eliminates poison risk in async-adjacent code
- **`Arc<Mutex<SystemTime>>` → `Arc<AtomicU64>`** — `btsp_provider/tunnel.rs` `last_activity` now lock-free epoch millis
- **mDNS stats `Mutex` → `parking_lot::RwLock`** — `protocol_handlers.rs` read-heavy stats structure

#### Error Type Evolution (P1)
- **`SslKeylogError` → thiserror** — manual `Display`/`Error` impls replaced with `#[derive(thiserror::Error)]`

### June 22, 2026 -- Wave 123: Cross-Gate Trust Hardening

#### TrustedIssuerRegistry Security (P1)
- **`auth.trust_issuer` auth gate** — handler now requires BTSP-authenticated channel, valid ionic token, or co-resident UDS; previously dispatched before MethodGate check (effectively unauthenticated)
- **`try_verify_bearer` pre-dispatch** — ionic-token auth path for `auth.trust_issuer` and `auth.exchange_trust` now wired via `MethodGate::try_verify_bearer()` (populates `validated_claims` before gate-handled dispatch)

#### Cross-Gate Issuer Bootstrap (P1)
- **`BEARDOG_TRUSTED_ISSUERS` env var** — new env-based bootstrap for `TrustedIssuerRegistry`; format `public_key_base64:gate_id:family_id` (comma-separated); seeded at `MethodGate::new()` (both UDS and TCP servers)
- **`ENV_TRUSTED_ISSUERS` constant** — added to `beardog-config::env_keys::identity`

#### Exchange Trust Identity Fix (P1)
- **`auth.exchange_trust` `local_gate_id`** — response field now returns `node_id` (gate instance identity) instead of `primal_name` (product name); correct for 5-gate mesh where each gate has a unique `NODE_ID`

### June 21, 2026 -- Wave 120: WAN Periplasm Hardening + Deep Debt Sweep II

#### BTSP WAN Security Hardening (P1)
- **Mutual BTSP authentication** — server now computes `server_proof` HMAC in `HandshakeComplete`; client verifies server family membership (bidirectional trust)
- **TCP `btsp_family_verified` parity** — TCP BTSP path now sets `caller.btsp_family_verified = true` after handshake, matching UDS behavior
- **`family_id` persisted in `PeerTrustRecord`** — `seed_trusted_peer()` now stores `family_id: Option<String>` (previously accepted but discarded)
- **Post-handshake peer identity binding** — `CallerContext.peer_id` bound to BTSP session ID after TCP handshake

#### Primal Identity Unification (P1)
- **10 hardcoded `"beardog"` sites → resolved identity** — TCP/UDS servers, CLI client/health, IPC isomorphic, server transport/health socket, mDNS TXT, service mesh port
- **`PrimalIdentity.primal_name`** — new field binds encryption tags to runtime identity instead of product name; `encryption_tag()` now uses `self.primal_name`
- **Socket stems agnostic** — abstract namespace and filesystem socket paths use resolved primal name

#### Production Hardening (P1)
- **Graph permissions fail-closed** — collaboration lookup failure returns `not_yet_available` instead of silently downgrading to `Viewer`
- **Blocking I/O → async** — `streaming.rs` migrated from `std::fs` to `tokio::fs` / `AsyncReadExt` / `AsyncWriteExt`
- **`SocketConfigError` → thiserror** — manual `Display` + `impl Error` replaced with `#[derive(thiserror::Error)]`
- **`MinimalProtocolHandler`** — `discover_services` now logs `tracing::debug!` when returning empty
- **riboCipher dead handler** — `#[allow(dead_code)]` → `#[expect(dead_code, reason = "...")]` with documented wiring plan

#### Dependency Cleanup (P2)
- **Unused `aes`/`ctr`** — removed from `[workspace.dependencies]` (deferred Phase 7)
- **Service mesh port** — inline `.unwrap_or(8443)` → `DEFAULT_HTTPS_PORT` constant

#### Test Sweep (P2)
- **15 pre-existing test failures fixed** — adapter dispatch (9), compute client (1), Android/iOS platform (3), BTSP handler count (1), JSON-RPC error code (1)
- **Graph authorization tests** — updated for fail-closed behavior
- **Flaky sslkeylog test** — resilient to env-var race in parallel test runs

### June 20, 2026 -- Wave 119: Deep Debt Sweep — Modern Idiomatic Rust, Self-Knowledge, Structural Evolution

**92 files changed, +1,634 / -3,099 lines**

#### BTSP Trust Bootstrap Over WAN Mesh (P1)
- **BtspTcpClient + BtspConnection** — full 4-step BTSP handshake on client side with encrypted frame I/O (`tcp_ipc/client.rs`, `btsp_handshake/session.rs`)
- **Env-aware UPA registry** — `resolve_upa_registry_endpoint_from_env()` wired into `"upa"` and `"multi"` discovery arms
- **Trust DB seeding** — `seed_trusted_peer()` and `seed_trusted_peers_from_env()` for TOFU bootstrap from env vars or `btsp.trust.seed` RPC
- **Production BTSP mode** — `modes/server.rs` now respects `FAMILY_ID` via `resolve_security_mode()`
- **Provider dedup** — `peer_discovery.rs` solely owns address resolution; redundant methods removed from `contact_exchange.rs`
- **WAN timeouts** — `TCP_READ_TIMEOUT` configurable via `BEARDOG_TCP_READ_TIMEOUT_SECS` env var

#### Smart Refactoring (P1)
- **`server.rs` (811L) → `server/` module directory** — 7 files: mod, transport, attestation, health, registration, acme, tests
- **`orchestrator.rs` (851L) → pipeline stages** — 10 files: config, discovery, selection, generation, mixing, quality, orchestrator, tests

#### Modern Idiomatic Rust (P1)
- **Blocking I/O → async** — 4 async handlers migrated from `std::fs` to `tokio::fs` (genetic challenge, HSM storage, sslkeylog, TLS handshake)
- **`Arc<Mutex>` → `Arc<RwLock>`** — memory key manager (6 methods) + audit logger for read-heavy access patterns
- **11 error types → `thiserror::Error`** — `BondPersistenceError`, `TokenError`, `RegisterError`, `TlsConfigError`, `DiscoveryError`, `KmsError`, `ValidationError`, `VerificationError`, `ConstraintViolationError`, `AndroidError`, `StrongBoxError`
- **UID helper centralized** — `resolve_uid_from_proc()` deduplicated from 3 crates into `beardog-utils::platform`
- **Dependency cleanup** — removed unused `jni`; consolidated `hostname` → `whoami`, `dirs` → `directories`

#### Primal Self-Knowledge (P1)
- **`PRIMAL_NAME` wiring** — consolidated `DEFAULT_PRIMAL_NAME` to single source in `beardog-config`; added `resolve_primal_name()` helper
- **Hardcoded `"beardog"` removed** — 5 production sites now use env-aware identity resolution
- **Fake `discover_services()` removed** — no longer manufactures phantom compute/storage services; returns honest empty Vec with `tracing::warn`

#### Production Stub Evolution (P1)
- **mDNS discovery** — `listen_mdns_announcements()` now parses real `avahi-browse` output
- **Auth stub isolation** — `StubVerificationHandler` gated behind `#[cfg(any(test, feature = "test-utils"))]`
- **15+ stubs improved** — all discovery/dispatch/collaboration stubs now log actionable context with `tracing::warn!`

#### Pre-Existing Debt Fixed (P2)
- **`simd_crypto.rs` restored** — self-contained implementation after upstream `beardog_utils::simd` deletion
- **Circuit breaker test fixed** — half-open probe logic corrected
- **~20 clippy warnings cleaned** — doc backticks, `items_after_statements`, visibility, byte literals, error patterns

### June 19, 2026 -- Wave 117+: Deep Debt Execution — Security Hardening, Zero-Copy, Architecture Evolution

**145 files changed, 3,837 insertions, 11,638 deletions (-7,801 net LOC)**

#### Security Hardening (P0)
- **Integration API fake crypto → 501** — All BTSP/BirdSong/lineage crypto handlers now return HTTP 501 with honest messages instead of prefix-transform fake encryption. Tests assert 501 behavior.
- **Ed25519 proof verifier** — `DefaultProofVerifier` (placeholder) → `Ed25519ProofVerifier` (production `ed25519-dalek` signing/verification). Old placeholder renamed `PlaceholderProofVerifier`, gated `cfg(test)`.
- **Graph security audit honesty** — Deleted all `default_*()` hardcoded fake trust/metrics/security assessment data. Discovery methods return `Err` when collaboration network unreachable. Added `VerificationStatus` enum.
- **Biometric fail-closed** — iOS biometric auth returns `not_yet_available` in non-test builds. Android keystore XOR stub → `UnwiredAndroidKeystoreTransport` on production Android. StrongBox/TEE detection defaults `false`.
- **Entropy source honesty** — OS RNG labeled `source: "os_rng"`, `hardware_backed: false`, tier 0 with warning.

#### Architecture Evolution (P1)
- **tarpc ghost code removed** — `Protocol::Tarpc` → `Protocol::BinaryFrame`, `RouterConfig` simplified. JSON-RPC unambiguously primary.
- **262 clippy warnings → 0** — Across entire workspace including all test targets.
- **Production `.unwrap()` → proper error handling** — 6 crates fixed with `?`/`map_err`.
- **Hardcoded discovery → capability-based** — `*.ecosystem.internal` synthetic DNS removed. Network scan range env-driven. Integration API binds `127.0.0.1` by default.
- **Zero-copy IPC dispatch** — `JsonRpcRequest.method` → `Cow<'static, str>`. Handler registry returns `Vec<&'static str>`.
- **8 files >750 LOC** refactored at semantic boundaries (protocol_router, tcp_ipc, genetics_constraints, btsp_provider, crypto/hash, birdsong, primal_discovery, safe_android_provider).

#### Cleanup (P2)
- **CI pipeline** — Now runs `cargo test --workspace`, `cargo llvm-cov --fail-under-lines 90`, `cargo deny check`.
- **Orphan files deleted** — `pkcs11_provider.rs`, 8 root-level empty stub test files, workflow stubs.
- **Unused deps removed** — `jni`, `libc` from security/tunnel.
- **49 empty stub tests** → 21 implemented, 28 deleted.
- **6 E2E match arms** wired to module runners.
- **Verification handlers** — New `IdentityVerificationHandler` trait + `VerificationHandlerRegistry`.

### Jun 16, 2026 -- Wave 114: Mito-Beacon Acceptance (Genetics-Layer Wiring)

#### Added
- **Mito-beacon HMAC decode** (`ribocipher.rs`): `mito_tag()`, `mito_signal()`, `decode_mito_tag()`
  — HMAC-SHA256 truncated to 4 bytes, iterates known protocol types to verify tag against family seed
- **Mito-beacon routing** (UDS + TCP servers): `0xED` connections now decoded via FAMILY_SEED and
  dispatched to the correct handler (NDJSON, BTSP, probe, HTTP) — previously rejected with
  "mito-tier not yet implemented"
- **7 new unit tests** for mito-beacon encode/decode: determinism, per-protocol/seed differentiation,
  round-trip, wrong-seed rejection, garbage rejection

#### Fixed
- **Mode-detection race**: Mito-beacon signals (0xED) were correctly detected but immediately
  rejected, causing NUCLEUS launcher to see bearDog as non-responsive. Now decoded and routed
  identically to clear signals after HMAC verification.

### Jun 13, 2026 -- Wave 147: Doc Polish + Code Hygiene + BindMode Fix

#### Fixed
- **beardog-cli binary compilation**: Re-exported `BindMode` from `main.rs` — resolves
  pre-existing `error[E0433]` when compiling `beardog-cli` binary target (regression from Wave 109)

#### Removed
- **Completed migration guides** (fossilized to ecoPrimals):
  - `crates/beardog-traits/PROVIDER_TRAIT_MIGRATION_NOTICE.md` — zero legacy consumers remain
  - `crates/beardog-types/CONFIGURATION_MIGRATION.md` — zero legacy consumers remain
- **Workspace-excluded `crates/beardog/`** — placeholder crate, never compiled
- **10 completed migration comments** (`CLEANED:`, `REMOVED:`) across `beardog-types` and `beardog-core`

#### Changed
- **Ring/OpenSSL doc comments** (6 files): Corrected to reflect RustCrypto-only backend
  (Ring/OpenSSL variants kept for API compat, docs now state DEPRECATED)
- **Ring migration comment consolidation**: Trimmed repetitive celebratory comments
  across `crypto_dispatch.rs`, `factory.rs`, `software.rs`
- **ACME spec contradiction**: `specs/ACME_TLS_INTEGRATION_PATH.md` no longer says
  "design-only" — references implementation in `crates/beardog-acme/`
- **Doc metric sync** (7 docs): STATUS.md, ROADMAP.md, sporeprint/validation-summary.md,
  docs/README.md, specs/README.md, docs/references/ROOT_INDEX.md, .github/README.md —
  all synced to 226 methods, 14,974+ tests, 2,110 `.rs` files, Jun 13 dates

#### Metrics
- 226 JSON-RPC methods (217 registry + 9 pre-dispatch gate)
- 14,974+ tests, 169 suites, 0 failures (1 pre-existing in beardog-adapters)
- 2,110 `.rs` files (down from 2,125 after Wave 146 dead code removal)

### Jun 10, 2026 -- Wave 146: Debris Sweep — 9 Orphan Files + Doc Metric Sync

#### Removed
- **9 orphaned `.rs` files** (~66KB dead code, never compiled):
  - `beardog-utils/src/zero_copy/` — `safe.rs`, `buffer_management.rs`, `advanced_patterns.rs`,
    `advanced_optimization.rs` (never declared in `mod.rs`)
  - `beardog-genetics/src/genetics/spawning/` — `lineage.rs`, `workflows.rs` (broken syntax,
    never declared in `mod.rs`)
  - `beardog-core/src/zero_knowledge_bootstrap/` — `tests.rs`, `tests/mod.rs`,
    `tests/discovery_comprehensive_tests.rs` (superseded by wired `zero_knowledge_bootstrap_tests.rs`)

#### Changed
- **Root doc metric sync**: Aligned 6 docs (README, ARCHITECTURE, START_HERE, CONTEXT, ROADMAP,
  STATUS) to ground-truth — 226 methods, 14,974+ tests, 2,125 `.rs` files, Jun 10 dates.
- **Broken doc links fixed**: Removed stale `docs/sessions/` references from source code.

#### Metrics
- 226 JSON-RPC methods (217 registry + 9 pre-dispatch gate)
- 14,974+ tests, 169 suites, 0 failures
- 2,125 `.rs` files (down from 2,134 after Wave 145+146 debris removal)

### Jun 9, 2026 -- Wave 145: Pure Rust Crypto Dedup + Dead Code Cleanup

#### Changed
- **Pure Rust Crypto Transition**: Replaced `aws-lc-rs` with `rustls-rustcrypto` (pure Rust
  `CryptoProvider` for `rustls`). Replaced `rcgen` with `p256` + `x509-cert` for ACME CSR
  generation. 19 C-crypto crates banned in `deny.toml`.
- **Crypto Dedup**: Consolidated `BearDogCrypto` as canonical primitive layer — ChaCha20-Poly1305,
  SHA-256, secure random, constant-time compare all delegate through single implementation.
  Renamed `RustCryptoProvider` → `SoftwareHsmCryptoProvider` to resolve naming collision.
  Filled KDF/ECDSA gaps in `UniversalCryptoProvider`.
- **19 orphaned files removed** (~194KB dead code): abandoned crypto wrappers, stale test files,
  superseded bootstrap/utility modules.

#### Metrics
- 14,974+ tests, 169 suites, 0 failures
- 0 clippy warnings
- Pure Rust crypto: `rustls-rustcrypto`, `p256`, `x509-cert` — zero C/FFI crypto deps

### Jun 7, 2026 -- Wave 94: `capability.call` Routing Dispatcher (P1 Mesh Blocker)

#### Added
- **`capability.call` method**: Routing dispatcher that bridges Songbird's capability-addressed
  RPC convention to bearDog's concrete method namespace. Accepts
  `{"capability": "<domain>", "operation": "<method>", "args": {...}}` and routes to
  `{capability}.{operation}` (e.g., `tls.sign_handshake`, `btsp.negotiate`).
  This unblocks cross-gate federation peer TLS handshake — the sole blocker for 3-gate mesh.
- **Recursion guard**: `capability.call` cannot route to itself.
- **10 new tests**: Method exposure, routing to tls/health/btsp, error cases (missing params,
  missing fields, recursion, unknown capability).
- **`capability_registry.toml`**: Added `[capabilities.capability_router]` section.

#### Changed
- **`method_gate.rs`**: `capability.call` classified as Public (pre-auth primitive, same as
  `auth.issue_ionic` — security boundary is UDS filesystem permission).

### Jun 5, 2026 -- Wave 142: Deep Debt Cleanup — Smart Refactor + Stub Evolution + Protocol Rename

#### Changed
- **Smart refactor `ionic_token_handlers.rs`** (954→668L): Extracted trust management handlers
  (`auth.trust_issuer`, `auth.exchange_trust`, `auth.events.poll`, `auth.trusted_issuers`) into
  new `trust_handlers.rs` (317L). Clean domain boundary: token lifecycle vs trust topology.
- **`Protocol::Tarpc` → `Protocol::BinaryFrame`**: Renamed enum variant, config field
  (`enable_tarpc` → `enable_binary_frame`), and all references to accurately reflect the actual
  purpose (binary frame protocol sniffing) rather than the removed tarpc dependency. Default
  changed from `enable_tarpc: true` + `preferred: Tarpc` to `enable_binary_frame: false` +
  `preferred: JsonRpc` — JSON-RPC 2.0 is the primary architecture.
- **Ed448 handlers**: Migrated from `Result<Value, String>` to `Result<Value, BearDogError>`.
  Uses `BearDogError::not_yet_available` for deferred feature (< 0.1% server support).
  Removed dead crypto key imports. Added verify + missing-params test coverage.
- **Discovery engine hardcoding eliminated**: `192.168.1.0/24` replaced with env-driven
  `BEARDOG_HSM_NETWORK_SCAN_RANGES` (comma-separated CIDRs). Added `ENV_HSM_NETWORK_SCAN_TIMEOUT_MS`
  and `ENV_HSM_NETWORK_SCAN_PARALLEL` for full config control.
- **Mobile ephemeral entropy evolved**: Placeholder `vec![1, 2, 3, 4, 5]` → cryptographically
  random 32-byte context via `rand::random()`. Simulated sensor data → randomized values
  using `mul_add` FMA optimization.

#### Metrics
- 15,004+ tests passing, 169 suites, 0 failures
- 0 clippy warnings, 0 files >800L in production

### Jun 5, 2026 -- Wave 141: Ecosystem Parity — Registry Move + Method Sync

#### Changed
- **`capability_registry.toml` → `config/capability_registry.toml`**: Moved to match ecosystem
  convention (biomeOS/petalTongue/sweetGrass pattern). Updated method count 223→226 and added
  `auth.exchange_trust`, `crypto.sign.ed25519`, `crypto.verify.ed25519`.
- bearDog confirmed at ecosystem **REFERENCE TIER**: zero gaps, zero `.unwrap()` in production,
  zero TODO/FIXME, zero stale tarpc, zero blocking debt.

#### Metrics
- 226 JSON-RPC methods (217 registry + 9 pre-dispatch gate)
- 15,004 tests passing, 169 suites, 0 failures
- 90.5% line coverage

### Jun 4, 2026 -- Wave 140: BD-TRUST-01 — Auto Trust Seeding via auth.exchange_trust

#### Added
- **`auth.exchange_trust` RPC method**: Bidirectional trust exchange for mesh auto-join.
  When called on a BTSP-authenticated channel (family seed proven), auto-registers the
  caller's Ed25519 public key as a trusted issuer and returns the local gate's identity.
  Eliminates manual `auth.trust_issuer` calls during mesh join.
- **`CallerContext.btsp_family_verified`**: New field set after successful BTSP handshake
  on TCP and UDS code paths. Enables `auth.exchange_trust` without requiring ionic tokens.
- Auto-derives DID from public key when `did` parameter is absent.
- Tests: `exchange_trust_*` (5 tests covering registration, unauthenticated rejection,
  DID derivation, gate-handled classification, Protected access level).

#### Metrics
- 15,004 tests passing, 169 suites, 0 failures

### Jun 4, 2026 -- Wave 139: Auth Event Bus + tarpc Cleanup

#### Added
- **`auth_event_bus` module**: Bounded, poll-based event log for cross-gate trust provenance.
  - `AuthEventKind` enum: `TrustIssuerRegistered`, `KeyExchangeCompleted`, `FamilyEnrollment`,
    `MeshJoin`, `MeshLeave` — maps 1:1 to rhizoCrypt's `MeshTrustEvent` wire DTOs.
  - `AuthEventBus`: Thread-safe bounded ring buffer + `tokio::sync::broadcast` for future streaming.
  - Wire format matches FRAGO `wave76c-beardog-auth-events-subscribe`.
- **`auth.events.poll` RPC method**: Gate-handled (Protected), returns events since a given
  Unix timestamp. Enables rhizoCrypt's `MeshEventListener` to consume trust events.
- **Event emission from `auth.trust_issuer`**: On successful registration, emits
  `TrustIssuerRegistered` event with issuer DID, fingerprint, and trust method.
- Tests: `auth_event_bus` (8 tests), `trust_issuer_emits_event`, `auth_events_poll_*` (3 tests).

#### Changed
- **tarpc debris cleanup**: Removed stale tarpc references from 10 doc comments across
  `server.rs`, `protocol.rs`, `tcp_ipc/mod.rs`, `zero_hardcoding.rs`, `crypto_service/`.
  Deleted orphan `multi_transport_tests.rs` (references deleted APIs). Updated test fixtures
  from `"tarpc"` to `"json-rpc"` protocol. `Protocol::Tarpc` enum retained in `beardog-ipc`
  for binary frame detection (structural, not a dependency).

#### Metrics
- 14,999 tests passing, 169 suites, 0 failures

### Jun 4, 2026 -- Wave 138: Phase 3.5 Relay Interface + Seed Fingerprint Validation

#### Added
- **`crypto.verify.ed25519` / `crypto.sign.ed25519`**: Phase 3.5 `CryptoProvider::call`
  aliases for Songbird relay-path Ed25519 signature verification. Routes to existing
  `handle_verify_ed25519` / `handle_sign_ed25519` handlers with full multi-encoding support.
- Tests: `phase35_crypto_provider_call_aliases_registered`, `phase35_verify_ed25519_is_protected`

#### Verified
- **`crypto.seed_fingerprint`**: Confirmed implementation matches westGate enrollment spec —
  `BLAKE3(HMAC-SHA256(family_seed, "seed-fingerprint-v1"))`, truncated to 16 bytes, hex-encoded.
  5 existing tests cover correctness, determinism, seed differentiation, error handling, routing.
- **S4 7-day gate**: Active through ~Jun 9, passive monitoring.

#### Metrics
- 225 JSON-RPC methods (217 registry + 8 pre-dispatch gate)
- 108 crypto handler methods
- 14,987 tests passing, 169 suites, 0 failures

### Jun 3, 2026 -- Wave 137: Deep Debt — Typed Handler Errors, Zero-Hardcoding, Dashmap 6

#### Changed
- **`MethodHandler::handle` returns `HandlerResult`**: Replaced `Result<Value, String>`
  with typed `HandlerError` enum (`MethodNotFound` / `InvalidParams` / `Application` /
  `Domain`) across all 14 handler implementations, the `MethodHandlerKind` dispatch
  enum, and `HandlerRegistry::route`. JSON-RPC error codes now derive from enum
  variants, eliminating string-contains matching. `From<String>` bridge ensures
  backward compatibility for existing handlers during gradual migration.
- **`route_with_outcome` uses structured error matching**: Dispatch phase and error
  code now derive from `HandlerError::error_phase()` / `json_rpc_code()` instead
  of string pattern matching on error messages.
- **`discover_by_capability(Vec<UniversalCapabilityType>)` renamed to
  `discover_by_typed_capability`**: Documents the type-system convergence gap
  between typed capability enums and string-based discovery pipeline.
- **Dashmap 5.5 → 6.2**: Upgraded concurrent map to latest stable (hashbrown 0.15,
  detached guards, `SharedValue` removed). Zero API breakage.

#### Fixed
- **7 hardcoded `"beardog"` fallbacks centralized**: All inline `"beardog"` string
  defaults now reference `env_keys::DEFAULT_PRIMAL_NAME`.
- **5 hardcoded `*.ecosystem.internal` defaults centralized**: Discovery and registry
  host defaults now reference `env_keys::DEFAULT_DISCOVERY_HOST` and
  `env_keys::DEFAULT_REGISTRY_HOST`.

#### Added
- `HandlerError` enum with `contains()`, `is_empty()`, `json_rpc_code()`,
  `error_phase()`, `into_json_rpc_error()` methods.
- `HandlerResult` type alias for handler return types.
- `DEFAULT_PRIMAL_NAME`, `DEFAULT_DISCOVERY_HOST`, `DEFAULT_REGISTRY_HOST` constants
  in `env_keys.rs`.

### Jun 3, 2026 -- Wave 136: Trust Hardening + Phase 3.5 Design

#### Security Fixes (P0)
- **`auth.trust_issuer` moved to PROTECTED**: Unauthenticated callers can no
  longer inject trusted issuers. Requires valid ionic token in Enforced mode.
- **DID ↔ key binding on register**: `TrustedIssuerRegistry::register()` now
  validates that the supplied `did:key:z6Mk...` matches the canonical DID
  derived from the Ed25519 public key. Returns `RegisterError::DidKeyMismatch`
  on mismatch. Prevents trust-store poisoning with mismatched DID/key pairs.
- **`iss` binding in verification**: `verify_with_registry()` now checks that
  `payload.iss` matches the registered DID after Ed25519 signature verification.
  Tokens with valid signature but mismatched `iss` are rejected (prevents
  key-confusion attacks).

#### Added
- `did_from_verifying_key()` / `did_matches_key()` — canonical DID derivation
  and validation helpers in `trusted_issuer_registry`.
- `RegisterError` type for structured error reporting from issuer registration.
- `iss_mismatch_prevents_remote_verify` test — validates the new iss binding.
- `register_validates_did_key_binding` test — validates DID/key binding.
- `did_from_key_roundtrip` test — validates DID derivation.

### Jun 3, 2026 -- Wave 135: Cross-Gate Trust + Covalent Mesh Security

#### Added
- **Cross-gate trusted issuer registry** (`trusted_issuer_registry.rs`): Thread-safe
  registry of remote gate Ed25519 public keys, enabling multi-gate ionic token
  verification without per-request key exchange.
- **Cross-gate token claims** (`ionic_token.rs`): `IonicTokenPayload` now carries
  optional `gate_id` (issuing gate's `NODE_ID`) and `family_id` claims. Backward
  compatible via `serde(default, skip_serializing_if)`.
- **`auth.trust_issuer` RPC**: Register a remote gate's public key as trusted,
  with metadata (`gate_id`, `family_id`, trust method).
- **`auth.trusted_issuers` RPC**: List all registered trusted issuers for audit.
- **`issue_ionic_token_with_gate()`**: Issue tokens with embedded gate identity
  for cross-gate verifiers to identify the issuing gate.
- **`GateIdentity` struct**: Carries `node_id` + `family_id` for token issuance.
- **`verify_with_registry()`**: Core cross-gate verification function — tries
  local key, then registry issuers, then ad-hoc key.

#### Changed
- **`auth.verify_ionic`**: Now supports cross-gate verification via three key
  sources (local → trusted registry → ad-hoc `issuer_key` param). Returns
  `verification_source` ("local" | "remote" | "adhoc") and remote issuer
  metadata when applicable.
- **`MethodGate`**: Now holds a `TrustedIssuerRegistry` for pre-dispatch token
  verification against registered remote gate keys.
- **`MethodGate::check()`**: Bearer token verification uses `verify_with_registry`
  — tokens from trusted remote gates are now accepted for protected methods.
- **Capability registry**: Added `auth.trust_issuer` and `auth.trusted_issuers`
  to `config/capability_registry.toml`.

#### Tests
- 8 new tests in `trusted_issuer_registry`: local verification, remote
  verification with registered issuer, ad-hoc key, idempotent registration,
  list/remove, and full cross-gate roundtrip (token issued on gate A, verified
  on gate B).
- All existing ionic token tests updated for new API and passing.

### Jun 3, 2026 -- Wave 134: ACME Smart Refactor + Stub Evolution + Dep Cleanup

#### Changed
- **ACME client smart refactor**: Split `client.rs` (860 lines) into 4 cohesive modules:
  - `client/mod.rs` — struct, constructor, protocol core (directory, account, order, challenges)
  - `client/config.rs` — `AcmeConfig`, HTTP bootstrap, `Directory` type
  - `client/renewal.rs` — daemon loop, expiry checks, renewal scheduling
  - `client/issuance.rs` — CSR generation, order finalization, polling, cert download
  All 36 tests preserved and passing.
- **Production stub evolution**: Silent no-ops now emit `warn!` when registry URL
  is configured but client not implemented (`primal_self_knowledge.rs`,
  `beardog-discovery/discovery.rs`). Unimplemented capability discovery now
  warns instead of silently succeeding (`trait_impl.rs`).
- **Dead dependency removal**: `hostname` removed from `beardog-tunnel` and root
  binary `Cargo.toml` (zero usage confirmed in both).

### Jun 3, 2026 -- Wave 133: Deep Debt Audit + Env Migration Wave 5

#### Fixed
- **Windows `.expect()` panic removed**: `platform/mod.rs` `default_socket_endpoint()`
  now uses `unwrap_or_else` with a fallback named pipe instead of panicking.
- **iOS XPC hardcoded identifier**: `SocketEndpoint::XPC("com.ecoprimals.beardog")`
  now derives from `ENV_PRIMAL_NAME` at runtime (self-knowledge pattern).

#### Changed
- **Env literal migration Wave 5** (~35 string literals → `env_keys` constants):
  - `system.rs`: 10 literals → `env_keys` (app name, version, instance, workers, etc.)
  - `system_logging.rs`: 2 literals → `env_keys` (log rotation)
  - `compliance.rs`: 2 literals → `env_keys` (audit retention/frequency)
  - `testing.rs`: 5 literals → `env_keys` (test/benchmark config)
  - `security/mod.rs`: 6 literals → `env_keys` (rate limiting)
  - `core_learning.rs`: 4 literals → `env_keys` (online learning)
  - `zero_hardcoding.rs`: 12 literals → `env_keys` (ports + timeouts)
  - `primal_identity.rs`: 2 literals → `env_keys` (family/node ID)
  - `beardog-ipc/lib.rs`: local `ENV_IPC_RESOLVE_TARGET_PARAM_KEY` → centralized
- **`env_keys.rs` expanded**: ~25 new constants added for system, logging, compliance,
  testing, benchmarks, timeouts, rate limiting, and IPC categories.

#### Verified
- `ring` confirmed ABSENT from all targets (`cargo tree -i ring --target all` → empty).
  deny.toml ban effective. Zero transitive ring dependencies.
- `unsafe` code: zero blocks in production (workspace `forbid(unsafe_code)` enforced).
- `.unwrap()` in production: zero (only `#[cfg(test)]` blocks).
- `todo!()`/`unimplemented!()`: zero in all .rs files.

### Jun 3, 2026 -- Wave 132: AI Type Migration + Mobile Feature Gate

#### Changed
- **AI deprecated modules migration (P2)**: Moved type definitions from
  `beardog-core/ai/hybrid_intelligence/{learning,neural_networks,learning_optimization}.rs`
  to `beardog-types/ai_config/{core_learning,core_neural_networks}.rs`.
  Deprecated modules are now thin re-exports. `learning_optimization.rs` deleted.
  -1,104 LOC from beardog-core, types centralized in beardog-types.
- **Mobile feature flag (P3)**: `beardog-security` now has `feature = "mobile"`
  that gates Android `StrongBox` and iOS Secure Enclave paths, mirroring
  the FIDO2 `feature = "fido2"` pattern. All `cfg(target_os = "android")`
  and `cfg(target_os = "ios")` in the HSM orchestrator updated to require
  `feature = "mobile"` as well.

### Jun 3, 2026 -- Wave 131: auth.verify_ionic Scopes Fix + Wave 73 Gap Analysis

#### Fixed
- `auth.verify_ionic` now always includes `scopes` array at top level of response
  (empty `[]` on error/invalid, actual scopes on success) -- unblocks primalSpring
  SecurityVerifier Enforced mode

#### Confirmed (No Code Change Needed)
- `health.liveness` already registered and returning `{"status":"alive"}` -- primalSpring
  report of -32601 is stale
- Android type stack (`HsmEntropyOrchestrator` -> `StrongBoxMultiCredentialProvider`)
  already `#[cfg(target_os = "android")]` gated -- no compile-time coupling on desktop
- AI deprecated modules (`learning.rs`, `neural_networks.rs`) have incompatible type
  shapes vs canonical `beardog_types::ai_config` (struct vs enum, different fields,
  missing types) -- NOT a simple import swap, requires type system redesign
- S4 auth monitoring: 7-day gate active (ends ~Jun 9), no issues reported

### Jun 3, 2026 -- Wave 130: Feature-gate quantum_crypto, Delete Deprecated Modules

#### Changed
- `quantum_crypto` module gated behind `feature = "quantum-crypto"` (disabled by default)
- Deleted `monitoring_unified/` (7 files) -- replaced by `canonical/monitoring/`
- Deleted `timeout_unified.rs` -- aliases inlined to `timeout.rs`
- Deleted `providers_unified/discovery.rs` -- re-export inlined to `mod.rs`
- Deep debt audit: zero `.unwrap()` in production code (all in `#[cfg(test)]`)

### Jun 2, 2026 -- Wave 129: grapheneGate Keystore Design, Pure-Rust Crypto Horizon

#### Changed
- Added `AndroidDeviceInfo::pixel_8a()` with Pixel 8a/akita/Tensor G3/Titan M2 defaults
- Added `AndroidKeymaster` transport variant for future hardware-backed keystore
- Backend selection via `BEARDOG_KEYSTORE_BACKEND` env var (memory vs keymaster)
- `is_production_ready()` method on `KeystoreTransportBackend` distinguishes mock from real
- Renamed `create_pixel8_graphene_config()` to `create_pixel8a_graphene_config()`
- Safe device detection falls back to `ANDROID_MODEL`/`ANDROID_MANUFACTURER` env vars
- `deny.toml` documents pure-Rust crypto horizon tracking (rustls-rustcrypto, rcgen alternatives)

### Jun 2, 2026 -- Wave 128: Env Migration Complete, Dependency Consolidation

#### Changed
- Env key centralization complete: 370+ inline env var strings migrated to `env_keys::` constants across 96 production files (waves 6-7)
- `env_keys.rs` now holds 803+ constants covering all bearDog env vars
- Only 3 external system vars (`ANDROID_NDK_HOME`/`NDK_HOME`) remain as intentional inline strings
- Removed `base64-url` crate (replaced with `base64::URL_SAFE_NO_PAD`)
- Replaced `crossbeam` meta-crate with `crossbeam-queue` (only `ArrayQueue`/`SegQueue` used)
- Added `beardog-config` dependency to `beardog-genetics`, `beardog-monitoring`, `beardog-utils`, `beardog-tower-atomic`, `beardog-deploy`
- Fixed doc test imports for `env_keys` in `beardog-tower-atomic`, `beardog-types`

### Jun 2, 2026 -- Wave 127: Stub Evolution, DNS-SD Wiring, File Splits, Safety Hygiene

#### Changed
- Fixed dead `if false` branch in `validate_key_access` with real keystore existence check
- Fixed `memory_key_manager::list_keys()` to enumerate stored keys
- Implemented `get_network_interfaces()` for Linux via `/sys/class/net`
- Wired DNS-SD/mDNS integration in `primal_discovery` via `MdnsDiscoveryClient`
- Split `tcp_ipc/server.rs` (814L), `btsp_provider.rs` (791L), `primal_discovery.rs` (779L) into focused submodules
- Added `#![forbid(unsafe_code)]` to `beardog-deploy`, `beardog-installer`, benchmarks

### Jun 2, 2026 -- Wave 126: Tokio Feature Trimming, Env Migration Wave 5

#### Changed
- Trimmed `tokio` from `features = ["full"]` to per-crate minimal feature sets
- Centralized ~90 raw env var strings across 40+ files (wave 5)
- Added explicit tokio feature overrides for all 18 workspace crates

### Jun 2, 2026 -- Wave 125: Ring Elimination

#### Changed
- Switched TLS crypto backend from `ring` to `aws-lc-rs` for `rustls`, `tokio-rustls`, `rcgen`
- Banned `ring` in `deny.toml`; `aws-lc-rs`/`aws-lc-sys` allowed wrapped by rustls/rcgen
- Changed `reqwest` to `rustls-tls-webpki-roots-no-provider` with explicit provider init

### Jun 2, 2026 -- Wave 124: Root Doc Sync, Debris Cleanup

#### Changed
- Updated method count 127 → 223 across README, STATUS, ARCHITECTURE, START_HERE, CONTEXT
- Removed false post-quantum claims and hickory-dns references
- Aligned `.env.example` variable names with `env_keys.rs`
- Deleted disabled `hardware_pkcs11_tests.rs`; rewrote tunnel integration test README
- Archived 16 Wave 67 handoffs and 3 impulses

### Jun 2, 2026 -- Wave 123: Env Migration Wave 4, Dependency Evolution, Cert Stack Upgrade

#### Changed
- Centralized ~200 raw env var strings across 20 production files (beardog-types, beardog-core, beardog-tunnel HSM, beardog-ipc) to `env_keys::` constants
- Replaced unmaintained `rustls-pemfile` (RUSTSEC-2025-0134) with `rustls-pki-types` `PemObject` API
- Upgraded `x509-parser` 0.16 → 0.18 and `rcgen` 0.13 → 0.14
- Unified `beardog-acme` x509-parser to workspace dependency

### Jun 2, 2026 -- Wave 122: ACME CSR Evolution, Android Mock Honesty, Env Migration Wave 3

#### Changed
- Replaced ACME CSR placeholder with proper PKCS#10 DER generation via `rcgen` (ECDSA P-256)
- Android `MemoryKeystoreTransport` now reports honest capabilities (`strongbox_available: false`, `hardware_backed: false`)
- Added runtime `tracing::warn!` on Android stub keystore paths
- Centralized ~130 raw env var strings (network_discovery, security, network, runtime_config, self_discovery)
- Proper PKCS#8 PEM export via `cert_private_key_pem()`

### Jun 2, 2026 -- Wave 121: Env Migration Wave 2, Quantum Stub Removal, Test Refactoring

#### Changed
- Centralized ~30 raw env var strings across btsp_handshake, socket_config, handlers/utils, modes/server, platform
