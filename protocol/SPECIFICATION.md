# YourKeep Protocol Specification (v1.0.0)

This document defines the normative specification of the YourKeep cryptographic protocol, matching the production reference engine implementation.

---

## 1. Overview

The YourKeep protocol defines a deterministic, stateless method for sharding and recovering sensitive files using Reed-Solomon Erasure Coding and multi-envelope XChaCha20-Poly1305 encryption.

```text
Input File ➔ Encrypted Object ➔ Reed-Solomon split ➔ Postcard Envelope ➔ Fragments
```

---

## 2. Cryptographic Components

### 2.1 Reed-Solomon Erasure Coding
Unlike Shamir's Secret Sharing (which duplicates the full ciphertext size into every share), YourKeep uses **Reed-Solomon Erasure Coding** over **GF(2⁸)** with the primitive polynomial:
\[p(x) = x^8 + x^4 + x^3 + x + 1 \quad (\text{hex: } \texttt{0x11D})\]

- A payload of size $S$ is split into $T$ data shards and $P = N - T$ parity shards.
- The size of each shard is approximately $S / T$, making the storage overhead highly efficient for large documents or media.
- Reassembling any $T$ out of $N$ shards recovers the original payload.

### 2.2 Key Derivation (HKDF-SHA256)
All operational keys are derived from a 24-word recovery phrase seed using HKDF-SHA256:
- **Seed**: Generated from the 24-word phrase.
- **Wrapping Key** ($K_{\text{wrap}}$): Derived using HKDF-Expand with info `b"yourkeep:v1:file-key-wrap"`.
- **Metadata Key** ($K_{\text{meta}}$): Derived using HKDF-Expand with info `b"yourkeep:v1:recovery-metadata"`.

### 2.3 Symmetrical Encryption (XChaCha20-Poly1305)
The protocol uses XChaCha20-Poly1305 with a 24-byte nonce (IV) and a 16-byte Poly1305 authentication tag.

---

## 3. Cryptographic Envelope (`EncryptedObject`)

To protect metadata (such as filename, file size, and payload type) without exposing it to the sharding layer, YourKeep uses a nested envelope struct:

```rust
struct EncryptedObject {
    format_major: u16,
    format_minor: u16,
    object_id: Uuid,
    recovery_metadata_nonce: [u8; 24],
    payload_nonce: [u8; 24],
    encrypted_recovery_metadata: Vec<u8>,
    payload_ciphertext: Vec<u8>,
}
```

### Encryption Steps:
1. **File Key Generation**: Generate a cryptographically secure random 32-byte `file_key`.
2. **File Key Wrapping**: Encrypt `file_key` with $K_{\text{wrap}}$ using a 24-byte random `file_key_nonce` and AAD `b"yourkeep:v1:file-key-wrap"`.
3. **Payload Encryption**: Encrypt the raw file content with `file_key` using a 24-byte random `payload_nonce` and AAD `b"yourkeep:v1:object-payload"`.
4. **Metadata Encryption**: Build `RecoveryMetadata` (containing `encrypted_file_key`, `file_key_nonce`, file size, BLAKE3 checksum, and optional filename/mimetype). Serialize with **Postcard** and encrypt with $K_{\text{meta}}$ using a 24-byte random `recovery_metadata_nonce` and AAD `b"yourkeep:v1:recovery-metadata"`.
5. **Serialization**: Serialize `EncryptedObject` using Postcard to produce `object_bytes`.

---

## 4. Sharding and Fragment Layout

### 4.1 Reed-Solomon Split
Before splitting `object_bytes`:
1. A 8-byte little-endian length prefix containing `object_bytes.len() as u64` is prepended to `object_bytes`.
2. The prefix + payload data is padded with trailing zeros to make it divisible by $T$ (threshold).
3. The data is split into $T$ equal-size data shards.
4. $N - T$ parity shards are generated using Reed-Solomon erasure coding.

### 4.2 Fragment File Serialization
Each fragment is a binary envelope containing:

```text
┌──────────────────────┬───────────────────────┬───────────────────────────┬──────────────────┐
│ Magic Bytes "YKFRG1" │ Header Length (4B LE) │ Postcard Header (var-len) │ Shard Bytes (var)│
└──────────────────────┴───────────────────────┴───────────────────────────┴──────────────────┘
```

1. **Magic Signature**: `b"YKFRG1"` (6 bytes).
2. **Header Length**: 4 bytes, little-endian `u32`, indicating the size of the serialized `FragmentHeader`.
3. **Postcard Header**: The serialized `FragmentHeader` struct using Postcard binary serialization.
4. **Shard Bytes**: The raw data or parity shard bytes.

### `FragmentHeader` Struct
```rust
struct FragmentHeader {
    format_major: u16,
    format_minor: u16,
    job_id: Uuid,
    object_id: Uuid,
    fragment_set_id: Uuid,
    fragment_index: u16,      // SSS/RS Index (0 to N-1)
    fragment_count: u16,      // Total fragments (N)
    threshold: u16,           // Threshold (T)
    payload_size: u64,        // Shard payload size
    object_checksum: [u8; 32], // BLAKE3 checksum of the serialized EncryptedObject
    fragment_checksum: [u8; 32], // BLAKE3 checksum of the raw shard bytes
}
```

Since the header is serialized using **Postcard** (which encodes integers as variable-length varints), offsets of the fields inside the header are variable. Implementations MUST parse the header length prefix first, read the specified amount of bytes, and deserialize it using a Postcard-compliant decoder.