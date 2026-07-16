# Glossary

This document defines terminology used throughout the YourKeep protocol documentation.

---

## AEAD (Authenticated Encryption with Associated Data)

A class of encryption algorithms that provide both confidentiality and integrity. Any modification to encrypted data is detected during decryption.

---

## XChaCha20-Poly1305

The authenticated encryption algorithm (AEAD) used by the YourKeep protocol. It combines the XChaCha20 stream cipher with the Poly1305 authenticator, utilizing a 256-bit key and a 24-byte nonce.

---

## Fragment

A single output file produced by the protocol after encryption and Reed-Solomon sharding. A threshold number of fragments can reconstruct the original encrypted payload.

---

## Nonce / Initialization Vector (IV)

A unique value supplied to an encryption algorithm to ensure that encrypting identical plaintext with the same key produces different ciphertext. XChaCha20-Poly1305 uses a 24-byte nonce.

---

## HKDF (HMAC-based Extract-and-Expand Key Derivation Function)

A key derivation function based on HMAC-SHA256 used to derive secure subkeys (like wrapping keys and metadata keys) from the 24-word recovery phrase seed.

---

## KEK (Key Encryption Key)

The wrapping key derived using HKDF and used to encrypt the random file key before sharding.

---

## Reed-Solomon Erasure Coding

A threshold-based error correction/erasure coding algorithm over Galois Field GF(2^8). It divides the payload into $T$ data shards and $N-T$ parity shards. Any $T$ shards can reconstruct the original payload.

---

## Payload

The original data provided to the protocol before encryption and fragmentation.

---

## Postcard

A compact binary serialization format designed for resource-constrained environments. Used by the protocol to serialize headers and envelope structures.

---

## Threshold ($T$)

The minimum number of fragment shards required to reconstruct the encrypted payload.

---

## Zero-State

A design philosophy in which the protocol maintains no persistent catalog, database, online registry, or synchronized metadata. Recovery depends solely on the fragments and the information they contain.