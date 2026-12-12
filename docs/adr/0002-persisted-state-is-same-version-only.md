# 2. Restoring persisted state is supported only within the same program version

- Status: Accepted
- Date: 2026-12-13

## Context

The main use of the persistence workflow is resuming after a restart or an interruption. A
program serializes the durable part of its state, stops (cleanly or not), starts again, then
deserializes the saved data into `<Type as Recallable>::Memento` and applies it with `recall` or
`try_recall`. In this scenario the same build of the program writes and reads the data.

Keeping persisted data across program versions has never been a goal. When data is written by
one version and read by another whose type definitions changed, the outcome depends on the codec
and on the exact change. Experiments with `#[recallable_model]`, starting from
`Config { volume: u8, muted: bool }`:

| Change in the reading version | `serde_json` | `postcard` |
|---|---|---|
| Add `brightness: u8` | Deserialization error (`missing field`) | Deserialization error (end of buffer) |
| Rename a field | Deserialization error | Succeeds; values are read by position |
| Replace `muted: bool` with `level: u8` | Deserialization error | Succeeds with `level: 1`; the old `true` is reinterpreted |
| Add `brightness: Option<u8>` | Succeeds with `None`; `recall` overwrites the live `Some(_)` value | Deserialization error |

Some of these fail loudly, but others succeed and silently put wrong values into the live object.

Making cross-version restore dependable would need schema evolution support: per-field defaults,
aliases, explicit version tags, and migration between memento shapes. On the derive path, the
usual Serde tools for this (`#[serde(default)]`, `#[serde(alias)]`) are rejected by design
(ADR 0001). Building an alternative is a substantial design effort, and the expected use cases
gain little from it.

## Decision

Restoring persisted state is supported only when the data is read by the same program version
that wrote it. "Same program version" means all of the following are unchanged between writing
and reading:

- the definition of the source type and of every type stored in its memento, including nested
  `#[recallable]` field types;
- the version of `recallable` and `recallable-macro`, because the shape of generated mementos is
  an implementation detail;
- the codec and its configuration.

Restoring data written by a different program version is unsupported, and its result is
unspecified. It may fail to deserialize, it may succeed and apply wrong values, and it may
overwrite live fields in unexpected ways. Applications must not rely on any particular outcome.

This is a correctness limitation, not memory-safety undefined behavior: the generated code is safe
Rust, and a mismatch cannot cause memory unsafety.

Recallable does not provide schema versioning or migration between memento shapes.

## Consequences

- The supported scope is small enough to state and test: write and read with the same build.
- Applications that might see data from another version, such as a snapshot file left behind by
  an upgrade, are responsible for detecting it and not restoring it. One way is to store a build
  or schema identifier next to the data and discard the data when the identifier does not match.
- Applications that need data to survive program upgrades should own the persisted format: define
  the memento manually, version it, and implement `Recallable` and `Recall` or `TryRecall`
  themselves.
- Documentation should describe persistence as "resume the same program version", not as a
  long-term storage format.
- This decision can be revisited if cross-version restore becomes a real requirement. Any future
  support should be opt-in, so this decision does not need to be reversed for existing users.
