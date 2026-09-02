# YourKeep Protocol

**An open file format for recoverable, k-of-n file protection.**

YourKeep transforms a file locally into independently stored fragments. Recovery requires any `k` valid fragments out of `n`; no YourKeep account or server is part of the protocol.

[Protocol specification](protocol/SPECIFICATION.md) · [Published test vector](test-vectors/vectors.json) · [Security model](docs/SECURITY_MODEL.md) · [Threat model](docs/THREAT_MODEL.md) · [Security policy](SECURITY.md)

> **k-of-n means Reed–Solomon erasure coding, not Shamir secret sharing.** Protect mode encrypts the object before erasure coding; Split mode does not encrypt it.

## Protocol at a glance

### Protect — format 1.0

```text
file
  → XChaCha20-Poly1305 authenticated encryption
  → Reed–Solomon k-of-n encoding
  → n fragments

any k valid fragments + 24-word recovery phrase
  → reconstruct encrypted object
  → authenticate and decrypt
  → original file
```

Protect provides confidentiality, integrity, and redundancy. Operational keys are derived from a randomly generated 24-word recovery phrase with HKDF-SHA256. File contents and recovery metadata are encrypted before sharding.

### Split — format 1.1

```text
file
  → plaintext protocol envelope
  → Reed–Solomon k-of-n encoding
  → n fragments

any k valid fragments
  → reconstruct envelope
  → verify checksum
  → original file
```

Split provides redundancy and corruption detection, **not confidentiality**. It uses no encryption and no recovery phrase.

The normative field definitions, serialization rules, key-derivation labels, authenticated-data values, fragment layout, and version dispatch rules are in the [protocol specification](protocol/SPECIFICATION.md).

## Start here for review

| Review target | Source |
| --- | --- |
| Binary formats and algorithms | [Protocol specification](protocol/SPECIFICATION.md) |
| Interoperability fixture | [Test-vector documentation](test-vectors/README.md) and [JSON vector](test-vectors/vectors.json) |
| Security assumptions and limits | [Security model](docs/SECURITY_MODEL.md) and [threat model](docs/THREAT_MODEL.md) |
| Compatibility guarantees | [Compatibility rules](protocol/COMPATIBILITY.md) and [versioning policy](protocol/VERSIONING.md) |
| Vulnerability reporting | [Security policy](SECURITY.md) |

The current JSON fixture contains one Protect 1.0, 2-of-3 vector. Split 1.1 does not yet have a published vector. This repository does not currently provide an independent recovery CLI or additional language implementations.

## Publication scope

Public and reviewable in this repository:

- the normative protocol specification and compatibility rules in this repository;
- the security model and threat model;
- the published Protect interoperability fixture.

Not published in this repository:

- the official application, UI, product layer, and platform packaging;
- an independent recovery CLI;
- complete test-vector coverage for every published format.

This repository makes the file format and its security assumptions independently reviewable. It does not claim that the official application or its UI is open source.

## Independent recovery

A fragment set is self-describing: its headers carry the format version, set identity, shard index, total count, threshold, lengths, and BLAKE3 checksums. A compatible implementation can therefore group and validate fragments, reconstruct the serialized object from any `k` valid shards, and recover the original file according to its format version.

Recovery does not require:

- a YourKeep account;
- a YourKeep server or network connection;
- an active subscription;
- access to an app store;
- the continued operation of the YourKeep service.

Protect recovery still requires the correct 24-word recovery phrase. Split fragments contain unencrypted file data and must be stored accordingly.

## Repository contents

```text
protocol/       normative specification, compatibility, and versioning
docs/           design, security model, threat model, glossary, and FAQ
test-vectors/   published interoperability fixture
prompts/        optional implementation aids; not normative
examples/       reserved placeholders; no implementations are published here yet
```

The files under `prompts/` are optional aids. They are not part of the protocol, are not evidence of conformance, and must not replace review of the specification and published test data.

## Status

Protocol 1.1 documents Protect 1.0 and Split 1.1. This project has not claimed a third-party security audit. Review findings and independently reproduced test results are welcome through [issues](https://github.com/YourKeep/yourkeep/issues) and the process described in [CONTRIBUTING.md](CONTRIBUTING.md).

Licensed under the [Apache License 2.0](LICENSE).
