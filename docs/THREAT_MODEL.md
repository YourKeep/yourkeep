# Threat Model

This document describes the adversaries considered by the YourKeep protocol and the security goals the protocol is designed to achieve.

---

# Security Goals

The protocol is designed to provide:

- Confidentiality
- Integrity
- Threshold-based recovery
- Long-term recoverability
- Independence from any specific implementation or service

---

# Threat Model

The protocol considers the following classes of adversaries.

## Class I — Passive Observer

### Goal

Recover protected data.

### Capabilities

- Observe stored fragments.
- Observe transmitted fragments.
- Obtain fewer than the required threshold of fragments.

### Expected Result

The adversary learns nothing about the protected payload.

---

## Class II — Active Adversary

### Goal

Modify recovery data without detection.

### Capabilities

- Modify fragment contents.
- Replace fragments.
- Replay previously captured fragments.
- Corrupt stored data.

### Expected Result

Recovery fails due to integrity verification.

No corrupted plaintext is produced.

---

## Class III — Credential Attacker

### Goal

Recover encrypted data through offline guessing.

### Capabilities

- Obtain sufficient fragments.
- Perform unlimited offline password or PIN guessing.

### Expected Result

The protocol provides resistance through a memory-hard key derivation function.

Overall security depends on the entropy of the user's credentials.

---

## Class IV — Compromised Device

### Goal

Steal secrets during encryption or recovery.

### Capabilities

- Malware
- Keyloggers
- Memory inspection
- Screen capture
- Operating system compromise

### Expected Result

Out of scope.

The protocol assumes execution occurs on a trusted device.

---

# Out of Scope

The protocol does not attempt to defend against:

- Compromised operating systems
- Physical coercion
- Social engineering
- User credential disclosure
- Cloud provider availability
- Secure deletion
- Hardware failure beyond the available recovery threshold

---

# Security Philosophy

YourKeep minimizes trust by limiting the protocol's responsibilities.

Cryptography protects the data.

Implementations protect the execution environment.

Users protect their credentials.

No single component is expected to solve every security problem.