# YourKeep Cryptographic Test Vectors

This directory contains standardized test vectors to verify that any implementation of the YourKeep protocol complies with the mathematical specification.

## JSON Structure

Each test vector in `vectors.json` follows this structured schema:
- **`name`**: A unique identifier for the test case (e.g. `basic-2-of-3`).
- **`version`**: The protocol specification version (`1.0.0`).
- **`inputs`**:
  - `recovery_phrase`: The 24-word recovery phrase used as entropy seed.
  - `plaintext_utf8`: Human-readable version of the secret payload.
  - `plaintext_hex`: Hexadecimal-encoded representation of the secret bytes.
- **`parameters`**: The sharding configuration (`threshold` and `total_fragments`).
- **`fragment_set_id`**: The UUID grouping this sharding session.
- **`fragments`**:
  - `index`: The SSS/Reed-Solomon coordinate index of the shard.
  - `filename`: Standard filename suggested for the fragment (`fragment-{index}.bin`).
  - `payload_hex`: Hexadecimal bytes of the fully serialized fragment file.
- **`expected_output`**:
  - `plaintext_utf8`: Expected recovered UTF-8 string.
  - `plaintext_hex`: Expected recovered hexadecimal bytes.

## Verification Checklist

Any compliant implementation must parse the fragments, run Reed-Solomon reconstruction, extract the payload, run key derivation, decrypt the envelope, and match the outputs:
1. **Decode Header**: Verify magic signature `YKFRG1` and decode the Postcard header bytes.
2. **Reconstruct Object**: Reassemble the `object_bytes` using Reed-Solomon erasure coding.
3. **Derive Key**: Run HKDF-Expand to derive $K_{\text{wrap}}$ and $K_{\text{meta}}$ from the recovery phrase seed.
4. **Decrypt Payload**: Decrypt the ciphertext using XChaCha20-Poly1305.
5. **Verify Match**: Confirm the output matches `expected_output.plaintext_hex`.