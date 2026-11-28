# yourkeep-recover

An independent, offline command-line tool that recovers files from YourKeep fragments.

It exists so that recovering your files never depends on the YourKeep apps, on app stores, or on the YourKeep project still being around. It is written from the public [protocol specification](../protocol/SPECIFICATION.md), shares no code with the YourKeep apps, and must recover every [official test vector](../test-vectors/vectors.json) byte for byte (checked on every change).

It only **reads** fragments. It does not create backups.

| Format | Mode | Needs |
| --- | --- | --- |
| 1.0 | Protect (encrypted) | any `k` fragments + the 24-word recovery phrase |
| 1.1 | Split (not encrypted) | any `k` fragments |

## Install

Download the binary for your system from the [releases page](https://github.com/YourKeep/yourkeep/releases), or build it yourself with Rust 1.80 or later:

```sh
cd recover
cargo build --release --locked
# binary: target/release/yourkeep-recover
```

## Use

```sh
# What is in these fragments, and can it be recovered?
yourkeep-recover inspect /path/to/fragments

# Recover everything that has enough fragments into ./Recovered
yourkeep-recover recover /path/to/fragments
```

- Give files or folders, in any mix. Folders are read one level deep.
- File names do not matter: fragments are recognised by their content, so renamed fragments work. Other files are ignored.
- Fragments from several backups can be mixed; each backup is recovered separately.
- For encrypted backups you are asked for the recovery phrase once; it is not shown while typing. For scripts, use `--phrase-file FILE` or pipe the phrase on standard input.
- Recovered files keep the name stored inside the backup (made safe: no folders, no `..`). Existing files are never overwritten; a second copy becomes `name (2).ext`.
- `-o FOLDER` chooses where recovered files go (default `./Recovered`).
- Exit code `0`: everything recovered (or, for `inspect`, everything recoverable). `1`: something could not be recovered. `2`: usage error.

A backup made from several files or a folder is a `.zip` inside; open it with your system's archive tool after recovery.

Nothing is sent over the network.

## Limits

- Everything is processed in memory. The YourKeep apps limit a single backup to 1 GB on desktop and 100 MB on mobile.
- A backup created with a newer format is reported as **unsupported**, not as damaged.

## License

Apache License 2.0, like the rest of this repository.
