# YourKeep Protocol Changelog

All notable changes to the YourKeep Cryptographic Specification will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [1.1.1] - 2026-11-28

No change to any format. Existing fragments are unaffected.

### Fixed
- Specification: the Reed-Solomon field polynomial was written as `x^8 + x^4 + x^3 + x + 1`; the hex value `0x11D` was correct and corresponds to `x^8 + x^4 + x^3 + x^2 + 1`.

### Clarified
- Specification: exact seed derivation (BIP-39 seed with empty passphrase), HKDF salt `yourkeep:v1`, data/parity shard order, the encoding matrix, and removal of padding after reconstruction.

### Added
- Test vectors: Protect 1.0 3-of-5 with a Unicode file name, Protect 1.0 6-of-10 binary, Protect 1.0 ZIP bundle, Split 1.1 2-of-3, Split 1.1 6-of-10 binary.
- `recover/`: `yourkeep-recover`, an independent, recovery-only implementation checked against all vectors in CI.

### Removed
- `prompts/`: AI prompt templates. They were not part of the protocol.

## [1.1.0] - 2026-08-12

### Added
- **Split Mode Specification (Format 1.1)**: Formal definition of `SplitObject` for redundancy-only Reed-Solomon sharding without encryption, requiring no recovery words.
- **Recovery State Machine**: Formal rules for distinguishing `ProtectedV1` (1.0), `SplitV1` (1.1), and unknown versions (`UnsupportedFormat`).
- **Clean Error Semantics**: Normative guidance distinguishing genuine data corruption from unsupported future protocol versions.

---

## [1.0.0] - 2026-07-16

### Added
- **v1.0.0 Specification**: Formal definition of Reed-Solomon Erasure Coding over GF(256), XChaCha20-Poly1305 envelope layout, and HKDF-SHA256 key derivation.
- **Official Test Vectors**: Initial suite of test cases to verify compliance of independent implementations.
