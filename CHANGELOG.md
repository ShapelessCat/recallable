# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Enum support: `#[derive(Recallable)]` works on all enums (including variants with
  `#[recallable]` fields); `#[derive(Recall)]` and `#[recallable_model]` are available for
  enums with assignment-only fields and explicitly skipped markers written as
  `::core::marker::PhantomData<T>` or `::std::marker::PhantomData<T>`

### Changed

- Only fields of `PhantomData` types that are decorated with `#[recallable(skip)]` can include
  generic type parameters for lifetimes.

- **Breaking:** `From<Type>` generation for mementos is now opted into per item with
  `#[recallable(impl_from)]`. The `impl_from` and `full` Cargo features are removed.
  The feature was not additive: enabling it anywhere in a build added
  `Memento: From<FieldType>` bounds to every derive in every crate, which broke derives whose
  `#[recallable]` fields have concrete types without such a `From` impl. To migrate:
  - drop `impl_from` / `full` from your `recallable` dependency (use `features = ["serde"]` in
    place of `full`);
  - add `#[recallable(impl_from)]` to each type that needs `From<Type>`, and to the derived
    types of its `#[recallable]` fields, which the generated `From` impl converts too;
  - write the attribute after `#[derive(Recallable)]` or `#[recallable_model]`.

- **Breaking:** `#[recallable(...)]` on an enum variant is now a compile error instead of being
  ignored.

### Fixed

- Const generic markers now emit proper helper types in generated code

- `impl_from` codegen for enums and structs with unit variants

- `#[recallable_model]` combined with an item-level `#[recallable(...)]` attribute, such as
  `#[recallable(skip_memento_default_derives)]`, no longer fails with "derive helper attribute is
  used before it is introduced"; item-level `#[recallable(...)]` attributes are now moved after
  the injected derive

- `#[recallable_model]` now mirrors `#[cfg_attr(..., recallable(skip))]` as
  `#[cfg_attr(..., serde(skip))]` and rejects conflicting `recallable` +
  `serde(skip)` combinations under the same `cfg_attr`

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

[Unreleased]: https://github.com/ShapelessCat/recallable/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/ShapelessCat/recallable/releases/tag/v0.2.0
[0.1.0]: https://github.com/ShapelessCat/recallable/releases/tag/v0.1.0
