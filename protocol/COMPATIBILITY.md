# Protocol Compatibility

This document defines the compatibility guarantees of the YourKeep protocol.

Long-term recoverability depends on stable protocol evolution. Every protocol revision must preserve compatibility according to the rules defined below.

---

# Versioning

The protocol follows Semantic Versioning.

```
MAJOR.MINOR.PATCH
```

- **MAJOR** — Breaking protocol changes.
- **MINOR** — Backward-compatible protocol extensions.
- **PATCH** — Editorial corrections, clarifications, and non-functional updates.

---

# Backward Compatibility

Within the same major version, backward compatibility is mandatory.

A compliant implementation of version:

```
vMAJOR.MINOR.PATCH
```

must successfully recover fragments produced by every earlier release within the same major version.

Example:

```
v1.5.0
```

must recover fragments created by:

- v1.0.0
- v1.1.0
- v1.4.2

without modification.

---

# Breaking Changes

Breaking changes are permitted only when introducing a new major version.

Breaking changes include, but are not limited to:

- Fragment binary format
- Cryptographic algorithms
- Required protocol fields
- Recovery semantics
- Version interpretation

Any breaking change requires a new major protocol version.

---

# Unknown Fields

Implementations should ignore optional fields that they do not recognize unless the specification explicitly states otherwise.

Unknown optional fields must not prevent recovery.

---

# Version Detection

Every fragment contains a protocol version identifier.

Implementations must determine compatibility from the version identifier before attempting recovery.

If an unsupported major version is detected, recovery must fail with a clear error message.

---

# Compatibility Matrix

| Version | Status | Compatibility |
|----------|--------|---------------|
| v1.x | Active | Current baseline protocol |