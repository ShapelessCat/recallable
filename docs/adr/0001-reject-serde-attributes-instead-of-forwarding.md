# 1. Reject Serde attributes on generated mementos instead of forwarding them

- Status: Accepted
- Date: 2026-12-12

## Context

With the `serde` feature enabled, `#[derive(Recallable)]` generates a memento that derives
`serde::Deserialize`. The intended persistence flow is: serialize the source value, deserialize
the bytes into the generated memento, then apply it with `Recall` or `TryRecall`.

Serde attributes on the source item, such as `#[serde(rename = "...")]`,
`#[serde(rename_all = "...")]`, `#[serde(default)]`, `#[serde(tag = "...")]`, or
`#[serde(with = "...")]`, change the serialized shape of the source. Before commit `9521ae1`
the macro silently ignored them, so the generated memento expected a different shape than the
source produced. That mismatch appeared only at runtime, as a deserialization error or as
wrong data.

Forwarding the attributes to the memento looks like the obvious fix, but it is not mechanical:

- Some attributes only make sense on the source side (`skip_serializing_if`, `serialize_with`,
  `into`) and must be dropped or translated.
- Some attributes interact with what the memento omits or replaces. For example `flatten`,
  `default`, or `with` on a field marked `#[recallable]`, whose memento type differs from the
  field type.
- Container attributes such as `tag`, `content`, `untagged`, `transparent`, `from`, and
  `try_from` change the shape of the whole type and would each need their own rules.
- Doing this correctly means the macro has to encode Serde's attribute semantics and follow
  them as Serde evolves. That ties `recallable-macro` closely to one serialization framework.

The crate aims to stay loosely coupled to serialization frameworks: the traits are
codec-agnostic, and Serde support is an optional feature. Deep knowledge of Serde attributes
inside the macro goes against that aim.

In current use, models handled by the derive macros rarely need Serde attributes other than
`#[serde(skip)]` on fields that are also `#[recallable(skip)]`.

## Decision

The macro does not forward Serde attributes to generated mementos and does not implement
per-attribute translation rules.

When the `serde` feature of `recallable-macro` is enabled, `#[derive(Recallable)]` (and
therefore `#[recallable_model]`) rejects Serde attributes at compile time. This applies to the
item, enum variants, and fields, including attributes nested in `cfg_attr`. The single
exception is field-level `#[serde(skip)]` on a field that is also marked `#[recallable(skip)]`
under the same `cfg_attr` conditions. The error tells the user to define the memento manually
and implement `Recallable` and `Recall` or `TryRecall`.

When the `serde` feature is disabled, no Serde attribute check runs.

This was implemented in `9521ae1` (`fix(macro): reject unsupported serde attributes on
mementos`) in `recallable-macro/src/serde_attributes.rs`.

## Consequences

- A shape mismatch between the source and the memento is now a compile error. It no longer
  shows up as a runtime surprise.
- Users who need custom Serde configuration must write the memento and the trait impls by
  hand. This is documented in the README and in the macro docs.
- Schema-evolution techniques that rely on Serde attributes, such as `#[serde(default)]` for
  newly added fields, are not available on the derive path.
- Any future support has to stay compatible with this behavior. Lifting the rejection for a
  specific attribute is a non-breaking change; forwarding attributes silently is not an
  option.

## Future direction

This is deliberately not a high priority. When it is revisited, the preferred direction is a
mechanism that lets users configure the generated memento's (de)serialization without
`recallable-macro` having to understand Serde's attribute set. One example is a
`recallable`-owned attribute whose contents pass through to the memento as-is, under the
user's responsibility. Hard-coding forwarding rules for individual Serde attributes is not the
preferred direction.
