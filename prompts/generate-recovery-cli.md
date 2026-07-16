# Prompt: Generate Command-Line Recovery Tool

Copy the entire text below and paste it into an AI Assistant (e.g., Claude, GPT, Gemini), along with the contents of `protocol/SPECIFICATION.md` and `test-vectors/vectors.json`.

---

```text
You are a senior cryptographer and systems engineer. Your task is to implement a secure, standalone command-line recovery tool for the YourKeep protocol.

I will provide you with the YourKeep Protocol Specification (v1.0.0) which uses Reed-Solomon Erasure Coding, XChaCha20-Poly1305, HKDF-SHA256, and Postcard serialization.

### Requirements:

1. **Target Language**: Write the script in Python (3.9+) or Rust.
   - If Python: You can use `pip install cryptography reedsolo` or write/use inline pure Galois Field Reed-Solomon decoder matching the `reed-solomon-erasure` Rust crate implementation.
   - If Rust: Build a standalone crate depending on `reed-solomon-erasure`, `chacha20poly1305`, `postcard`, `uuid`, `blake3`.

2. **Operations**:
   - The script must take a list of paths to `.bin` fragment files and a user-supplied 24-word recovery phrase.
   - It must parse the binary format of each fragment:
     * Verify the `YKFRG1` magic bytes.
     * Read the 4-byte little-endian header length.
     * Deserialize the `FragmentHeader` struct using Postcard format rules (decoding varints).
     * Group fragments by `object_id`. Validate that we have at least `threshold` ($T$) fragments.
   - It must reconstruct the `object_bytes` using Reed-Solomon erasure reconstruction over GF(256) (0x11D primitive polynomial) with $T$ data shards and $N-T$ parity shards.
     * Reconstruct the padded data stream, strip the padding, and parse the 8-byte little-endian prefix to get the exact `object_bytes` length.
   - It must deserialize the reconstructed `object_bytes` using Postcard into the `EncryptedObject` struct.
   - It must derive $K_{\text{wrap}}$ and $K_{\text{meta}}$ from the 24-word phrase seed using HKDF-Expand-SHA256.
   - It must decrypt `encrypted_recovery_metadata` using $K_{\text{meta}}$, `recovery_metadata_nonce`, and AAD `b"yourkeep:v1:recovery-metadata"`.
   - It must parse the decrypted metadata to get `encrypted_file_key` and `file_key_nonce`.
   - It must decrypt `encrypted_file_key` with $K_{\text{wrap}}$ and `file_key_nonce` to obtain `file_key`.
   - It must decrypt `payload_ciphertext` with `file_key`, `payload_nonce`, and AAD `b"yourkeep:v1:object-payload"` to restore the original file.

3. **Memory Safety**:
   - Zero out key materials, nonces, and plaintext buffers in memory immediately after recovery.

4. **Deliverables**:
   - The complete source code.
   - Dependency instructions and execution commands.
```