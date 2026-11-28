# YourKeep Cryptographic Test Vectors

This directory contains standardized test vectors to verify that any implementation of the YourKeep protocol complies with the mathematical specification.

## JSON Structure

Each test vector in `vectors.json` follows this structured schema:
- **`name`**: A unique identifier for the test case (e.g. `basic-2-of-3`).
- **`version`**: The protocol specification version (`1.0.0`).
- **`format`**: The object format: `"1.0"` (Protect, encrypted) or `"1.1"` (Split, not encrypted).
- **`description`**: What the case covers.
- **`inputs`**:
  - `recovery_phrase`: The 24-word recovery phrase (Protect vectors only; Split vectors have none).
  - `plaintext_utf8`: Human-readable version of the payload (only for text payloads).
  - `plaintext_hex`: Hexadecimal-encoded representation of the secret bytes.
- **`parameters`**: The sharding configuration (`threshold` and `total_fragments`).
- **`fragment_set_id`**: The UUID grouping this sharding session.
- **`fragments`**:
  - `index`: The SSS/Reed-Solomon coordinate index of the shard.
  - `filename`: File name suggested for the fragment. Names carry no meaning; implementations must not rely on them.
  - `payload_hex`: Hexadecimal bytes of the fully serialized fragment file.
- **`expected_output`**:
  - `plaintext_utf8`: Expected recovered UTF-8 string (older vector only).
  - `plaintext_hex`: Expected recovered hexadecimal bytes.
  - `filename`, `content_type`: Expected values stored in the object's metadata, or `null`.

## Cases

| Name | Format | k-of-n | Covers |
| --- | --- | --- | --- |
| `basic-2-of-3` | 1.0 | 2-of-3 | Original v1.0.0 vector, short text |
| `protect-3-of-5-named` | 1.0 | 3-of-5 | Unicode file name and content type |
| `protect-6-of-10-binary` | 1.0 | 6-of-10 | App default, 4 KiB binary, no metadata |
| `protect-2-of-3-bundle-zip` | 1.0 | 2-of-3 | ZIP bundle of several files and a folder |
| `split-2-of-3` | 1.1 | 2-of-3 | Split, no recovery phrase |
| `split-6-of-10-binary` | 1.1 | 6-of-10 | Split, 4 KiB binary |

Implementations should recover each case from all fragments and from any `k` of them, and should reject a fragment whose bytes were changed.

`recover/tests/vectors.rs` runs exactly these checks against `yourkeep-recover`.

## Verification Checklist

Any compliant implementation must parse the fragments, run Reed-Solomon reconstruction, extract the payload, run key derivation (Protect only), decrypt the envelope (Protect only), and match the outputs:
1. **Decode Header**: Verify magic signature `YKFRG1` and decode the Postcard header bytes.
2. **Reconstruct Object**: Reassemble the `object_bytes` using Reed-Solomon erasure coding.
3. **Derive Key**: Run HKDF-Expand to derive $K_{\text{wrap}}$ and $K_{\text{meta}}$ from the recovery phrase seed.
4. **Decrypt Payload**: Decrypt the ciphertext using XChaCha20-Poly1305.
5. **Verify Match**: Confirm the output matches `expected_output.plaintext_hex`.