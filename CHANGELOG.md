# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-12-13

This release contains breaking changes. Entries marked **Breaking** describe what to change.

### Added

- Enum support: `#[derive(Recallable)]` works on all enums (including variants with
  `#[recallable]` fields); `#[derive(Recall)]` and `#[recallable_model]` are available for
  enums with assignment-only fields and explicitly skipped markers written as
  `::core::marker::PhantomData<T>` or `::std::marker::PhantomData<T>`

- `#[recallable(impl_from)]` item-level attribute to generate `From<Type>` for the memento of
  that type only (replaces the `impl_from` Cargo feature, see "Removed")

### Changed

- **Breaking:** Serde attributes on the generated memento are now a compile error.
  This covers `#[recallable_model]` and, with the `serde` feature, the derives.
  v0.2.0 accepted attributes such as `#[serde(rename = "...")]` silently.
  The one exception is `#[serde(skip)]` on a field that also has `#[recallable(skip)]`.
  To migrate, remove these attributes; see `docs/adr/0001-reject-serde-attributes-instead-of-forwarding.md`

- **Breaking:** a `PhantomData` field whose type uses a lifetime parameter (for example
  `PhantomData<&'a T>`) must now be marked `#[recallable(skip)]`. v0.2.0 skipped such fields
  automatically; now they are rejected as borrowed fields. To migrate, add `#[recallable(skip)]`

- **Breaking:** `#[recallable(...)]` on an enum variant is now a compile error instead of being
  ignored

- Restoring persisted state is documented as supported only within the same program version
  (same type definitions, same `recallable` / `recallable-macro` versions, same codec
  configuration); see `docs/adr/0002-persisted-state-is-same-version-only.md`

- Upgraded the macro crate to `syn` 3. The MSRV stays at Rust 1.88

### Removed

- **Breaking:** the `impl_from` and `full` Cargo features. The `impl_from` feature was not
  additive: enabling it anywhere in a build added `Memento: From<FieldType>` bounds to every
  derive in every crate, which broke derives whose `#[recallable]` fields have concrete types
  without such a `From` impl. To migrate:
  - drop `impl_from` / `full` from your `recallable` dependency (use `features = ["serde"]` in
    place of `full`);
  - add `#[recallable(impl_from)]` to each type that needs `From<Type>`, and to the derived
    types of its `#[recallable]` fields, which the generated `From` impl converts too;
  - write the attribute after `#[derive(Recallable)]` or `#[recallable_model]`

### Fixed

- Const generic parameters that are reachable only through where-clause bounds and skipped
  fields no longer fail to expand; their markers now emit proper helper types

- `#[recallable_model]` combined with an item-level `#[recallable(...)]` attribute, such as
  `#[recallable(skip_memento_default_derives)]`, no longer fails with "derive helper attribute is
  used before it is introduced"; item-level `#[recallable(...)]` attributes are now moved after
  the injected derive

- `#[recallable_model]` now mirrors `#[cfg_attr(..., recallable(skip))]` as
  `#[cfg_attr(..., serde(skip))]`, so the skipped field is no longer serialized, and rejects
  conflicting `recallable` + `serde(skip)` combinations under the same `cfg_attr`

## [0.2.0] - 2026-03-27

### Added

- Comprehensive `GUIDE.md` for detailed library documentation

- "Generated Code" section in README showing `cargo expand` output

- `#[recallable(skip_memento_default_derives)]` struct-level attribute to suppress default
  `Clone`/`Debug`/`PartialEq` derives on the generated memento

### Changed

- Memento type visibility now matches the source struct (e.g. `pub(crate) struct` ->
  `pub(crate) struct Memento`)

## [0.1.0] - 2026-03-01

### Added

- `Recallable`, `Recall`, and `TryRecall` traits with blanket `TryRecall` impl for all
  `Recall` types

- `#[derive(Recallable)]` — generates companion memento struct, exposed as
  `<T as Recallable>::Memento`

- `#[derive(Recall)]` — generates infallible state restoration

- `#[recallable_model]` attribute macro — injects both derives plus optional serde
  integration

- `#[recallable]` field attribute for recursive recalling

- `#[recallable(skip)]` field attribute to exclude fields from memento

- `serde` feature (default) — memento derives `Deserialize`;
  `#[recallable_model]` adds `Serialize` and `#[serde(skip)]`

- `impl_from` feature — generates `From<Struct>` for memento type

- `no_std` compatible

[Unreleased]: https://github.com/ShapelessCat/recallable/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/ShapelessCat/recallable/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/ShapelessCat/recallable/releases/tag/v0.2.0
[0.1.0]: https://github.com/ShapelessCat/recallable/releases/tag/v0.1.0
