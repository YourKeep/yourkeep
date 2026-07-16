# Protocol Versioning

The YourKeep protocol follows Semantic Versioning (SemVer).

Protocol versions are expressed as:

```
MAJOR.MINOR.PATCH
```

Version numbers describe the protocol specification, not any particular software implementation.

---

# MAJOR Version

A MAJOR version indicates an incompatible protocol revision.

A new MAJOR version is required whenever an implementation conforming to an earlier MAJOR version cannot reliably recover fragments produced by the new version.

Examples include:

- Changes to the fragment binary format.
- Changes to required protocol fields.
- Changes to cryptographic algorithms.
- Changes to recovery semantics.
- Changes that invalidate existing test vectors.

Example:

```
1.x.x → 2.0.0
```

---

# MINOR Version

A MINOR version introduces backward-compatible protocol enhancements.

A MINOR release MUST NOT prevent compliant implementations of the same MAJOR version from recovering previously generated fragments.

Examples include:

- New optional metadata.
- Additional optional protocol features.
- New optional cryptographic profiles.
- Additional compatibility guidance.

Example:

```
1.2.0 → 1.3.0
```

---

# PATCH Version

A PATCH version contains no protocol changes.

PATCH releases are limited to:

- Editorial corrections.
- Clarifications.
- Documentation improvements.
- Additional examples.
- Additional implementation guidance.

PATCH releases MUST NOT modify protocol behavior.

Example:

```
1.3.0 → 1.3.1
```

---

# Version Identifier

Every protocol fragment MUST include the protocol version specified by the binary format.

Implementations MUST determine protocol compatibility using this version identifier before attempting recovery.

---

# Compatibility Rules

Within the same MAJOR version:

- Recovery compatibility is mandatory.
- PATCH releases are fully compatible.
- MINOR releases are backward compatible.

A new MAJOR version is required whenever compatibility cannot be preserved.

---

# Specification Authority

Protocol behavior is defined exclusively by the published specification.

If an implementation behaves differently from the specification, the specification takes precedence.