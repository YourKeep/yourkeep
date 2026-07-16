# Contributing to YourKeep

Thank you for your interest in contributing to the YourKeep protocol.

YourKeep is a security-critical project. Every contribution should prioritize correctness, clarity, compatibility, and long-term maintainability.

---

# Guiding Principles

When contributing to this project, please remember:

- The protocol is the source of truth.
- Correctness is more important than convenience.
- Compatibility is more important than new features.
- Simplicity is preferred whenever security is not reduced.

---

# Before You Contribute

Please read the following documents before submitting changes:

- `README.md`
- `protocol/SPECIFICATION.md`
- `protocol/compatibility.md`
- `docs/SECURITY_MODEL.md`

Understanding the protocol is essential before proposing changes.

---

# Protocol Changes

Any modification that changes protocol behavior MUST include:

- Updates to `protocol/SPECIFICATION.md`
- Updated protocol version if required
- Updated compatibility documentation if applicable
- Updated test vectors
- Updated documentation where necessary

Protocol changes should not be submitted without corresponding test vectors.

---

# Test Vectors

Every protocol implementation MUST remain compatible with the published test vectors.

If protocol behavior changes legitimately, new test vectors MUST be included.

Existing test vectors MUST NOT be modified unless the protocol specification explicitly changes.

---

# Pull Requests

Please ensure that every pull request:

- Has a clear title.
- Explains the motivation.
- Explains any compatibility impact.
- Includes documentation updates when appropriate.
- Includes new or updated test vectors when protocol behavior changes.

Small, focused pull requests are preferred.

---

# Security

Never submit code that intentionally weakens the protocol.

Security-related issues should be reported privately according to `SECURITY.md`.

Do not publish vulnerabilities before responsible disclosure.

---

# Discussions

Questions, ideas, and design discussions are welcome.

Before proposing protocol changes, consider whether the change:

- Improves long-term interoperability.
- Preserves backward compatibility.
- Keeps implementations simple.
- Maintains cryptographic soundness.

---

# Thank You

YourKeep is an open protocol designed for long-term interoperability.

Every thoughtful contribution helps ensure that data protected today can still be recovered decades into the future.