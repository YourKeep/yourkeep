# YourKeep

> Local-first encrypted backup with an open cryptographic protocol.

[![Protocol](https://img.shields.io/badge/Protocol-v1.0.0-emerald)](protocol/SPECIFICATION.md)
[![License](https://img.shields.io/badge/License-Apache%202.0-blue)](LICENSE)

YourKeep is an open cryptographic protocol for protecting high-value secrets.

Rather than depending on proprietary applications, cloud services, or specialized hardware, YourKeep encrypts data locally, splits it into redundant fragments, and publishes the complete protocol required to recover those fragments.

The protocol is public.

The implementation is replaceable.

Your data remains recoverable.

---

# Why

Digital secrets often outlive software.

Applications are discontinued.

Operating systems become obsolete.

Cloud services disappear.

Backups are only valuable if they remain recoverable decades into the future.

YourKeep solves this problem by making the **protocol**, rather than any individual application, the long-term foundation.

Anyone can implement the protocol.

Anyone can verify an implementation.

Anyone can recover their own data.

---

# Protocol as the Product

Applications come and go.

Protocols endure.

This repository contains the complete specification required to build compatible backup and recovery software.

Because the protocol is fully documented, implementations can be developed by:

- the YourKeep project
- independent developers
- organizations
- future software ecosystems
- AI-assisted code generation

No single application is required for long-term recovery.

---

# Repository Structure

```text
yourkeep/
├── protocol/          # Protocol specification
├── docs/              # Design and security documentation
├── prompts/           # AI implementation prompts
├── test-vectors/      # Official protocol test vectors
├── README.md
├── LICENSE
├── SECURITY.md
├── CONTRIBUTING.md
└── CODE_OF_CONDUCT.md
```

---

# Design Principles

- Local-first
- Open protocol
- Stateless architecture
- No server dependency
- No account requirement
- Long-term compatibility
- Cryptographically verifiable
- Implementation independent

---

# Long-Term Recovery

Even if the original application no longer exists, recovery remains possible.

The published specification contains everything required to build a compatible implementation.

Modern AI systems can also generate protocol-compatible recovery tools directly from the published specification.

Official test vectors allow every implementation to verify protocol compliance before recovering real data.

---

# Documentation

- [Protocol Specification](protocol/SPECIFICATION.md)
- [Versioning Policy](protocol/VERSIONING.md)
- [Compatibility Rules](protocol/COMPATIBILITY.md)

- [Architectural Design](docs/DESIGN.md)
- [Security Model](docs/SECURITY_MODEL.md)
- [Threat Model](docs/THREAT_MODEL.md)
- [Glossary](docs/GLOSSARY.md)
- [FAQ](docs/FAQ.md)

- [AI System Prompt](prompts/system-prompt.md)
- [Generate Implementation](prompts/generate-implementation.md)
- [Generate Recovery CLI](prompts/generate-recovery-cli.md)

- [Test Vectors](test-vectors/README.md)

---

# License

Licensed under the Apache License 2.0.

See [LICENSE](LICENSE) for details.