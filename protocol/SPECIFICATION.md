# YourKeep Protocol Specification (v1.1.1)

This document defines the normative specification of the YourKeep cryptographic protocol, matching the reference engine implementation.

---

## 1. Overview

The YourKeep protocol defines a deterministic, stateless method for splitting, protecting, and recovering sensitive files using Reed-Solomon Erasure Coding over GF(2⁸), with optional multi-envelope XChaCha20-Poly1305 authenticated encryption.

The protocol defines two object format specifications under Version 1:
1. **Format 1.0 (Protect - Privacy + Redundancy)**: Authenticated encryption (`EncryptedObject`) with multi-layer key wrapping derived from a 24-word recovery phrase, followed by Reed-Solomon sharding.
2. **Format 1.1 (Split - Redundancy Only)**: Direct plaintext envelope (`SplitObject`) sharded via Reed-Solomon without encryption, requiring no recovery words or passwords.

```text
[Protect Mode - v1.0]
Input File ➔ EncryptedObject (XChaCha20-Poly1305) ➔ Reed-Solomon Split ➔ Postcard Envelopes ➔ Fragments (1.0)

[Split Mode - v1.1]
Input File ➔ SplitObject (Plaintext Envelope) ➔ Reed-Solomon Split ➔ Postcard Envelopes ➔ Fragments (1.1)
```

---

## 2. Cryptographic Components

### 2.1 Reed-Solomon Erasure Coding
Unlike traditional secret sharing (which duplicates the full ciphertext size into every share), YourKeep uses **Reed-Solomon Erasure Coding** over **GF(2⁸)** with primitive polynomial:
\[p(x) = x^8 + x^4 + x^3 + x^2 + 1 \quad (\text{hex: } \texttt{0x11D})\]

- A serialized object payload of size $S$ is prepended with an 8-byte little-endian length prefix and padded to a multiple of threshold $T$.
- The data is split into $T$ data shards and $P = N - T$ parity shards.
- The size of each shard is approximately $(S + 8) / T$, making the storage overhead optimal for large documents or media.
- Reassembling any $T$ out of $N$ valid shards deterministically recovers the original object payload.
- The first $T$ shards are the data shards (the padded, length-prefixed object, in order); the remaining $P$ are parity. The encoding matrix is the systematic Vandermonde-derived matrix used by Backblaze's JavaReedSolomon and by the Rust crate `reed-solomon-erasure` (`galois_8`). Implementations that build their own matrix must reproduce it exactly; the test vectors check this.
- After reconstruction, the first 8 bytes (little-endian `u64`) give the object length; bytes after the object are padding and are discarded.

### 2.2 Key Derivation (HKDF-SHA256, Format 1.0 only)
For Format 1.0 (Protected), all operational keys are derived from a 24-word recovery phrase seed using HKDF-SHA256:
- **Seed**: the standard 64-byte BIP-39 seed of the 24-word English phrase with an **empty passphrase** (PBKDF2-HMAC-SHA512, 2048 iterations, salt `"mnemonic"`). The mnemonic is the 24 English words in lowercase, joined by single spaces.
- **HKDF**: HKDF-SHA256 with salt `b"yourkeep:v1"` and the 64-byte seed as input key material; each key is a 32-byte HKDF-Expand output.
- **Wrapping Key** ($K_{\text{wrap}}$): info `b"yourkeep:v1:file-key-wrap"`.
- **Metadata Key** ($K_{\text{meta}}$): info `b"yourkeep:v1:recovery-metadata"`.

### 2.3 Symmetrical Encryption (XChaCha20-Poly1305, Format 1.0 only)
Format 1.0 uses XChaCha20-Poly1305 AEAD with a 24-byte random nonce and a 16-byte Poly1305 authentication tag.

---

## 3. Object Payloads

### 3.1 Format 1.0: `EncryptedObject` (Protected)
```rust
struct EncryptedObject {
    format_major: u16, // 1
    format_minor: u16, // 0
    object_id: Uuid,
    recovery_metadata_nonce: [u8; 24],
    payload_nonce: [u8; 24],
    encrypted_recovery_metadata: Vec<u8>,
    payload_ciphertext: Vec<u8>,
}

struct RecoveryMetadata {
    encrypted_file_key: Vec<u8>,
    file_key_nonce: [u8; 24],
    payload_size: u64,
    plaintext_checksum: [u8; 32], // BLAKE3
    content_type: Option<String>,
    filename: Option<String>,
}
```

#### Encryption Steps:
1. **File Key Generation**: Generate a cryptographically secure random 32-byte `file_key`.
2. **File Key Wrapping**: Encrypt `file_key` with $K_{\text{wrap}}$ using a 24-byte random `file_key_nonce` and AAD `b"yourkeep:v1:file-key-wrap"`.
3. **Payload Encryption**: Encrypt the raw file content with `file_key` using a 24-byte random `payload_nonce` and AAD `b"yourkeep:v1:object-payload"`.
4. **Metadata Encryption**: Build `RecoveryMetadata` (containing `encrypted_file_key`, `file_key_nonce`, file size, BLAKE3 checksum, and optional filename/mimetype). Serialize with **Postcard** and encrypt with $K_{\text{meta}}$ using a 24-byte random `recovery_metadata_nonce` and AAD `b"yourkeep:v1:recovery-metadata"`.
5. **Serialization**: Serialize `EncryptedObject` using Postcard to produce `object_bytes`.

---

### 3.2 Format 1.1: `SplitObject` (Split Only - Unencrypted)
```rust
struct SplitObject {
    format_major: u16, // 1
    format_minor: u16, // 1
    object_id: Uuid,
    payload_size: u64,
    plaintext_checksum: [u8; 32], // BLAKE3 of payload
    content_type: Option<String>,
    filename: Option<String>,
    payload: Vec<u8>,
}
```

#### Split Steps:
1. **Envelope Construction**: Populate `SplitObject` with `format_major = 1`, `format_minor = 1`, random `object_id`, original payload bytes, BLAKE3 checksum, and optional filename/mimetype metadata.
2. **Serialization**: Serialize `SplitObject` using Postcard to produce `object_bytes`.
3. **Sharding**: Direct `object_bytes` to Reed-Solomon sharding. No encryption or key derivation is performed.

---

## 4. Sharding and Fragment Layout

### 4.1 Fragment File Serialization
Each fragment file (`yk_v1_...bin` or `yk_v1_split_...bin`) is a self-contained binary envelope:

```text
┌──────────────────────┬───────────────────────┬───────────────────────────┬──────────────────┐
│ Magic Bytes "YKFRG1" │ Header Length (4B LE) │ Postcard Header (var-len) │ Shard Bytes (var)│
└──────────────────────┴───────────────────────┴───────────────────────────┴──────────────────┘
```

1. **Magic Signature**: `b"YKFRG1"` (6 bytes ASCII).
2. **Header Length**: 4 bytes, little-endian `u32`, indicating the byte size of the serialized `FragmentHeader`.
3. **Postcard Header**: The serialized `FragmentHeader` struct using Postcard binary serialization.
4. **Shard Bytes**: The raw Reed-Solomon data or parity shard bytes.

### 4.2 `FragmentHeader` Struct
```rust
struct FragmentHeader {
    format_major: u16,           // Major format version (e.g. 1)
    format_minor: u16,           // Minor format version (0 = ProtectedV1, 1 = SplitV1)
    job_id: Uuid,                // Unique sharding operation UUID
    object_id: Uuid,             // Canonical object UUID
    fragment_set_id: Uuid,       // Fragment set UUID
    fragment_index: u16,         // RS Shard Index (0 to N-1)
    fragment_count: u16,         // Total shards (N)
    threshold: u16,              // Reconstruction threshold (T)
    payload_size: u64,           // Shard payload byte length
    object_checksum: [u8; 32],   // BLAKE3 checksum of the serialized object bytes
    fragment_checksum: [u8; 32], // BLAKE3 checksum of the raw shard bytes
}
```

---

## 5. Recovery State Machine & Compatibility

Compliant implementations MUST parse `FragmentHeader.format_major` and `FragmentHeader.format_minor` to determine the recovery path:

```text
                                  Read Fragment Header
                                           │
                        ┌──────────────────┴──────────────────┐
                        ▼                                     ▼
             format_major == 1                        format_major != 1
                        │                                     │
         ┌──────────────┴──────────────┐                      │
         ▼                             ▼                      ▼
  format_minor == 0             format_minor == 1       UnsupportedVersion
 [Format 1.0: Protected]       [Format 1.1: Split]
         │                             │
 Requires 24-word phrase        No phrase required
         │                             │
   RS Reconstruct                RS Reconstruct
         │                             │
 XChaCha20 Decrypt             Postcard Deserialize
         │                             │
   Output Plaintext              Output Plaintext
```

### 5.1 Unknown Format Handling
If an implementation encounters a fragment with an unrecognized `(format_major, format_minor)` combination:
- It MUST NOT report the file as corrupted or invalid.
- It MUST report an `UnsupportedFormat { major, minor }` status, informing the user that this backup was created with a newer/different format and directing them to update or use a compatible protocol implementation.