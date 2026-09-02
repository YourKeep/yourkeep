# YourKeep Protocol Changelog

All notable changes to the YourKeep Cryptographic Specification will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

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
