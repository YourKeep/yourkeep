# Security Model

This document defines the security assumptions, guarantees, and limitations of the YourKeep protocol.

Understanding these boundaries is essential when evaluating the security provided by any implementation.

---

# 1. Security Guarantees

When implemented according to the specification, the protocol provides the following guarantees.

## Confidentiality

The payload is encrypted before fragmentation.

Without the required number of fragments and the correct user credentials, the plaintext cannot be recovered.

---

## Threshold Security

Fewer than the required threshold of fragments reveal no information about the protected secret.

---

## Integrity

Authenticated encryption detects unauthorized modification of encrypted data.

If authentication fails, implementations must reject the recovery attempt.

---

## Implementation Independence

Any implementation that conforms to the published specification and passes the official test vectors is expected to produce compatible results.

---

# 2. Security Assumptions

The protocol relies on several assumptions that cannot be enforced cryptographically.

## Trusted Execution Environment

Encryption and recovery are assumed to occur on a device that is not compromised by malware.

The protocol cannot defend against keyloggers, memory inspection, screen capture, or operating system compromise.

---

## User Credentials

The security of encrypted data depends on the entropy of the user's password or PIN.

Weak credentials may be vulnerable to offline guessing attacks.

---

## Fragment Availability

Recovery requires at least the configured threshold number of valid fragments.

If insufficient fragments remain, recovery is impossible.

---

# 3. Out of Scope

The following are intentionally outside the scope of the protocol.

- Cloud storage security
- User authentication
- Account management
- Device security
- Network security
- Backup synchronization
- Key escrow
- Secure deletion
- Physical security

Implementations may provide these features independently, but they are not defined by the protocol.

---

# 4. Security Philosophy

YourKeep minimizes trusted components.

The protocol assumes as little as possible and delegates platform-specific responsibilities to implementations.

Long-term recoverability is achieved through an open specification rather than dependence on any particular application, operating system, or service.