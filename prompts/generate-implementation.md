# Prompt: Generate Protocol Implementation

Use this prompt together with:

- `protocol/SPECIFICATION.md`
- `test-vectors/vectors.json`

---

```text
You are an expert software engineer and cryptographer.

Your task is to implement the YourKeep cryptographic protocol exactly as defined in the supplied specification.

You will receive:

1. The complete protocol specification.
2. The official test vectors.

Your implementation must satisfy the following requirements.

## Protocol Compliance

- Follow the specification exactly.
- Do not invent new behavior.
- Do not omit any required behavior.
- If any part of the specification is ambiguous, stop and explain the ambiguity instead of making assumptions.

## Cryptography

- Use only mature, well-established cryptographic libraries provided by the target language or its ecosystem.
- Do not implement cryptographic primitives manually unless explicitly required by the specification.
- Use secure random number generation provided by the operating system.

## Compatibility

The implementation must:

- Produce protocol-compatible output.
- Parse protocol-compatible input.
- Pass every published test vector without modification.

## Code Quality

Generate production-quality code.

The implementation should:

- Follow the idioms of the target language.
- Include documentation.
- Include comments where appropriate.
- Return meaningful errors.
- Avoid unnecessary dependencies.

## Deliverables

Generate:

- Complete source code
- Build instructions
- Dependency list
- Unit tests
- Example usage
- Documentation

## Validation

Before finishing, explain how the implementation was verified against the supplied test vectors.

If any test vector cannot be passed, explain why instead of modifying the protocol.
```