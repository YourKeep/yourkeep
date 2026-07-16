# Architectural Design Rationale

This document explains the engineering and cryptographic decisions behind the YourKeep protocol.

Rather than introducing new cryptographic primitives, YourKeep combines widely studied standards into a protocol designed for long-term portability, interoperability, and implementation simplicity.

---

# 1. Why Reed-Solomon Erasure Coding?

The primary goal of the protocol is to eliminate single points of failure without requiring trusted infrastructure.

YourKeep uses **Reed-Solomon Erasure Coding** over GF(2^8) because:

- **Storage Efficiency**  
  Unlike Shamir's Secret Sharing (where every share is the same size as the original file), Reed-Solomon splits a file of size $S$ into $T$ data shards of size $S/T$. This reduces storage overhead by a factor of $T$, which is crucial for archiving larger files, documents, or photos.

- **Threshold Recovery**  
  Any $T$ of $N$ fragments can reconstruct the original secret.

- **Implementation Maturity**  
  Reed-Solomon arithmetic over Galois Field GF(2^8) is highly optimized and widely implemented in standard communication and storage systems.

---

# 2. Why XChaCha20-Poly1305?

Secret sharing provides redundancy, but it does not encrypt data.

Before sharding, YourKeep encrypts the payload using XChaCha20-Poly1305.

Reasons include:

- **Extended Nonce (24 bytes)**  
  XChaCha20 uses a 192-bit nonce, allowing safe random nonce generation without risk of collision, even across millions of encryption sessions. This is a significant advantage over AES-GCM's 96-bit nonce.

- **Software Performance**  
  XChaCha20 is extremely fast in pure software implementations, eliminating the dependency on hardware-accelerated instructions (like AES-NI) to prevent timing side-channel attacks on low-cost devices.

- **Authenticated Encryption (AEAD)**  
  Guarantees confidentiality and integrity.

---

# 3. Why HKDF-SHA256?

YourKeep derives subkeys from the 24-word recovery phrase seed using **HKDF-SHA256** (HMAC-based Key Derivation Function).

- **High Entropy Input**  
  A 24-word recovery phrase seed has 256 bits of entropy. Because this entropy is extremely high, memory-hard KDFs (like Scrypt or Argon2) designed to resist weak password brute-forcing are unnecessary. A simple and fast HKDF is cryptographically optimal and highly portable. Note that this assumes the recovery phrase is cryptographically randomly generated. If users are allowed to choose their own custom phrases with lower entropy, memory-hard KDFs would be necessary.

---

# 4. Why a Stateless Protocol?

Many backup applications maintain catalogs, databases, cloud indexes, or synchronized metadata.

YourKeep intentionally does not.

A fragment contains only the information required for recovery.

The protocol maintains no global state, no online registry, and no dependency on any server.

Benefits include:

- No server dependency
- No account requirement
- No metadata synchronization
- No central catalog to leak archive information
- Long-term portability

Any implementation that follows the published specification can reconstruct compatible fragments.

---

# 5. Why an Open Specification?

Applications inevitably become obsolete.

Protocols can survive.

By publishing the complete specification, test vectors, and reference prompts, YourKeep ensures that future implementations can always be recreated—even if the original software no longer exists.

The protocol is intended to outlive any individual application, operating system, or programming language.