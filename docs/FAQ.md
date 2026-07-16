# Frequently Asked Questions

## What is YourKeep?

YourKeep is an open cryptographic protocol for securely backing up high-value secrets.

It defines how data is encrypted, fragmented, stored, and reconstructed without depending on any specific application, cloud service, or operating system.

---

## Is YourKeep an application?

No.

This repository contains the protocol specification.

Applications that implement the protocol may be developed by the YourKeep project, third parties, or generated from the published specification.

---

## Why publish the protocol instead of only the application?

Applications eventually become obsolete.

A public protocol allows anyone to build compatible software in the future, ensuring long-term recoverability.

---

## Does the protocol require YourKeep servers?

No.

The protocol is completely local.

No server, account, or online service is required for encryption or recovery.

---

## What happens if the original application disappears?

As long as the protocol specification remains available, compatible recovery software can always be implemented.

The protocol is designed to outlive any particular application.

---

## Can AI generate compatible recovery tools?

Yes.

The repository includes prompts designed to help modern AI systems generate compatible implementations.

All generated implementations should be validated using the published test vectors before being trusted with real data.

---

## Why are test vectors included?

Test vectors allow independent implementations to verify that they behave exactly as specified.

Passing all published test vectors is the minimum requirement for protocol compatibility.

---

## Is the protocol tied to a specific programming language?

No.

The specification is language-independent.

Any language capable of implementing the required cryptographic primitives can produce compatible software.

---

## Can commercial software implement the protocol?

Yes.

The protocol is openly documented, and the repository is released under the Apache License 2.0.

---

## Does YourKeep store my data?

No.

The protocol defines local encryption and fragmentation only.

Where fragments are stored is entirely controlled by the user or by the application implementing the protocol.

---

## Can the protocol be extended?

Yes.

Future versions may introduce new features while maintaining clear versioning and compatibility rules.

Compatibility requirements are documented in the protocol specification.

---

## Where should I start?

If you are:

- A user, begin with the project README.
- A developer, read `protocol/SPECIFICATION.md`.
- An auditor, review `docs/THREAT_MODEL.md`.
- An implementer, validate your implementation using `test-vectors/`.