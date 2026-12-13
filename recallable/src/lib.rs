//! # Recallable
//!
//! A crate for memento-based recall on live data structures.
//!
//! This crate provides the [`Recallable`], [`Recall`], and [`TryRecall`] traits, along with
//! derive macros for `Recallable` and `Recall`, and an attribute macro `recallable_model`
//! re-exported from `recallable_macro` for easy derivation.
//!
//! The crate itself is `#![no_std]`. Enabling the `serde` feature does not require `std`; it only
//! turns on macro-generated serde support, and it remains usable in `no_std` environments when
//! your serde stack is configured without `std`.
//!
//! For persisted state, serialize the source value, deserialize into the generated memento, then
//! apply it. Generated mementos are apply-side/deserialization targets, not the default
//! write-side/export format. Any Serde-compatible format can be used if it can target the
//! generated memento.
//!
//! Persisted state must be restored by the same program version that wrote it: the same type
//! definitions, the same `recallable` and `recallable-macro` versions, and the same codec
//! configuration. This covers resuming after a restart or an interruption. Restoring data written by a different program
//! version is unsupported and its result is unspecified; it may fail to deserialize, or it may
//! succeed and apply wrong values. The crate provides no schema versioning or migration.
//!
//! ## Motivation
//!
//! Many systems receive incremental updates where only a subset of fields change or can be
//! considered part of the state. This crate formalizes this pattern by defining a memento type for
//! a structure and providing a consistent way to apply such mementos safely.
//!
//! The crate intentionally does not prescribe one canonical memento shape for container-like
//! field types. A type may choose whole-value replacement, selective inner updates, or some other
//! domain-specific behavior, and the derive macros defer to that type's own
//! [`Recallable::Memento`] and [`Recall::recall`] implementations.

// Re-export the derive macros.
#![no_std]

extern crate self as recallable;

/// Attribute macro that prepares a struct or assignment-only enum for the Memento pattern.
///
/// Adds `#[derive(Recallable, Recall)]` automatically. When the `serde` feature is enabled,
/// also derives `serde::Serialize` on the source item and injects `#[serde(skip)]` on fields
/// marked with `#[recallable(skip)]`, so the source-side serde shape stays aligned with the
/// generated memento in the common path.
/// Complex enums with nested `#[recallable]` fields or non-marker
/// `#[recallable(skip)]` fields should derive [`Recallable`] and implement
/// [`Recall`] or [`TryRecall`] manually. For automatic enum recall, spell a skipped marker as
/// `::core::marker::PhantomData<T>` or `::std::marker::PhantomData<T>`, including the leading `::`.
///
/// Lifetime parameters are supported only when the generated memento can stay owned:
/// non-skipped fields may not borrow one of the item's lifetimes. Skipped borrowed
/// fields are allowed, and lifetime-bearing `PhantomData<_>` fields are allowed
/// only when explicitly marked `#[recallable(skip)]`, including markers such as
/// `PhantomData<&'a T>`.
///
/// This example requires the `serde` feature.
///
/// ```rust
/// # #[cfg(feature = "serde")]
/// # {
/// use recallable::{Recall, Recallable, recallable_model};
///
/// #[recallable_model]
/// #[derive(Clone, Debug)]
/// struct Settings {
///     volume: u8,
///     brightness: u8,
///     #[recallable(skip)]
///     on_change: fn(),
/// }
///
/// fn noop() {}
///
/// let mut settings = Settings { volume: 50, brightness: 80, on_change: noop };
/// let memento: <Settings as Recallable>::Memento =
///     serde_json::from_str(r#"{"volume":75,"brightness":60}"#).unwrap();
/// settings.recall(memento);
/// assert_eq!(settings.volume, 75);
/// assert_eq!(settings.brightness, 60);
/// // on_change is skipped — unchanged by recall
/// # }
/// ```
///
/// Enum example:
///
/// ```rust
/// # #[cfg(feature = "serde")]
/// # {
/// use recallable::{Recall, Recallable, recallable_model};
///
/// #[recallable_model]
/// #[derive(Clone, Debug, PartialEq)]
/// enum Mode {
///     Off,
///     On { level: u8 },
/// }
///
/// let mut mode = Mode::Off;
/// let memento: <Mode as Recallable>::Memento =
///     serde_json::from_str(r#"{"On":{"level":3}}"#).unwrap();
/// mode.recall(memento);
/// assert_eq!(mode, Mode::On { level: 3 });
/// # }
/// ```
pub use recallable_macro::recallable_model;

/// Derive macro that generates a companion memento type and the [`Recallable`] trait impl.
///
/// Supports structs directly.
/// Supports enums by generating an enum-shaped memento with matching variants.
/// For enums, `#[derive(Recall)]` and `#[recallable_model]` are available only
/// when every non-marker variant field is assignment-only.
/// Enums with nested `#[recallable]` fields or non-marker `#[recallable(skip)]`
/// fields can still derive [`Recallable`] and provide manual [`Recall`] or
/// [`TryRecall`] behavior.
///
/// The generated memento type mirrors the original item but replaces `#[recallable]`-annotated
/// fields with their `<FieldType as Recallable>::Memento` type and omits
/// `#[recallable(skip)]` fields.
/// The generated companion type has the same visibility as the input item.
/// Its fields are always emitted without visibility modifiers, so they remain private to the
/// containing module. This is intentional: mementos are meant to be deserialized and applied
/// alongside the source item, primarily via [`Recall::recall`] and [`TryRecall::try_recall`], with
/// only occasional same-file testing or debugging use.
/// For container-like field types, this is whatever memento shape that field type chose; the macro
/// does not special-case merge semantics.
/// With the item-level `#[recallable(impl_from)]` attribute, `#[derive(Recallable)]` also
/// generates `From<Type>` for the memento type, which is useful for in-memory snapshot flows and
/// requires `<FieldType as Recallable>::Memento: From<FieldType>` for each `#[recallable]` field.
///
/// When a skipped field would otherwise remove the last field-level mention of a
/// retained generic parameter, the derive keeps that generic alive with an
/// internal `PhantomData` marker on the generated memento. This matters for
/// cases like:
///
/// ```rust
/// use core::any::TypeId;
/// use core::marker::PhantomData;
/// use recallable::Recallable;
/// use std::string::String;
///
/// #[derive(Recallable)]
/// struct BoundDependent<T: From<U>, U> {
///     value: T,
///     #[recallable(skip)]
///     marker: PhantomData<U>,
/// }
///
/// type Left = <BoundDependent<String, &'static str> as Recallable>::Memento;
/// type Right = <BoundDependent<String, String> as Recallable>::Memento;
///
/// assert_ne!(TypeId::of::<Left>(), TypeId::of::<Right>());
/// ```
///
/// Here `U` is not a visible memento field, but it still matters because the
/// retained generic `T` depends on it through `T: From<U>`.
///
/// Lifetime parameters are supported only when the generated memento can stay owned:
/// non-skipped fields may not borrow one of the item's lifetimes. Skipped borrowed
/// fields are allowed, and lifetime-bearing `PhantomData<_>` fields are allowed
/// only when explicitly marked `#[recallable(skip)]`, including markers such as
/// `PhantomData<&'a T>`.
///
/// This example requires the `serde` feature.
///
/// ```rust
/// # #[cfg(feature = "serde")]
/// # {
/// use recallable::{Recall, Recallable};
///
/// #[derive(Clone, Debug, serde::Serialize, Recallable, Recall)]
/// struct Outer {
///     label: String,
///     #[recallable]
///     inner: Inner,
/// }
///
/// #[derive(Clone, Debug, serde::Serialize, Recallable, Recall)]
/// struct Inner {
///     count: u32,
/// }
///
/// // The memento type is accessible via the associated type
/// let memento: <Outer as Recallable>::Memento =
///     serde_json::from_str(r#"{"label":"updated","inner":{"count":99}}"#).unwrap();
///
/// let mut outer = Outer { label: "original".into(), inner: Inner { count: 0 } };
/// outer.recall(memento);
/// assert_eq!(outer.label, "updated");
/// assert_eq!(outer.inner.count, 99);
/// # }
/// ```
pub use recallable_macro::Recallable;

/// Derive macro that generates the [`Recall`] trait implementation.
///
/// For plain fields, `recall` assigns the memento value directly. For fields annotated
/// with `#[recallable]`, it recursively calls `recall` on the nested value.
/// Fields marked `#[recallable(skip)]` are left untouched.
/// For `#[recallable]` fields, replace/merge behavior comes from the field type's own
/// [`Recall`] implementation.
/// Enums are supported only when every non-marker variant field is
/// assignment-only. Fields of type `::core::marker::PhantomData<T>` or
/// `::std::marker::PhantomData<T>` are allowed when explicitly
/// marked `#[recallable(skip)]`.
/// Enums with nested `#[recallable]` fields or other skipped fields should
/// derive [`Recallable`] and implement [`Recall`] or [`TryRecall`] manually.
/// For supported enums, the derived implementation restores the target variant
/// from the memento directly.
///
/// Lifetime parameters are supported only when the generated memento can stay owned:
/// non-skipped fields may not borrow one of the item's lifetimes. Skipped borrowed
/// fields are allowed, and lifetime-bearing `PhantomData<_>` fields are allowed
/// only when explicitly marked `#[recallable(skip)]`, including markers such as
/// `PhantomData<&'a T>`.
///
/// This example requires the `serde` feature.
///
/// ```rust
/// # #[cfg(feature = "serde")]
/// # {
/// use recallable::{Recall, Recallable};
///
/// #[derive(Clone, Debug, serde::Serialize, Recallable, Recall)]
/// struct State {
///     score: i32,
///     #[recallable(skip)]
///     cached_label: String,
/// }
///
/// let mut state = State { score: 0, cached_label: "stale".into() };
/// let memento: <State as Recallable>::Memento =
///     serde_json::from_str(r#"{"score":42}"#).unwrap();
/// state.recall(memento);
/// assert_eq!(state.score, 42);
/// assert_eq!(state.cached_label, "stale"); // skip preserves the value
/// # }
/// ```
pub use recallable_macro::Recall;

/// A type that declares a companion memento type.
///
/// This trait intentionally does not prescribe one canonical memento shape for container-like
/// types. For example, one `Option`-like wrapper may choose `Self` as its memento while another
/// may choose `Option<T::Memento>` and perform selective inner updates.
///
/// ## Usage
///
/// ```rust
/// use recallable::{Recall, Recallable};
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Debug, Serialize)]
/// pub struct Accumulator<T> {
///     prev_control_signal: T,
///     #[serde(skip)]
///     filter: fn(&i32) -> bool,
///     accumulated: u32,
/// }
///
/// //vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv
/// // If we derive `Recallable` and `Recall` for `Accumulator`, the equivalent companion memento
/// // type and the `Recallable`/`Recall` implementations can be generated automatically.
/// // The generated companion type is exposed as
/// // `<Accumulator<T> as Recallable>::Memento`; its concrete struct name is an implementation
/// // detail of the derive.
/// //
/// // When deriving `Recallable`, a `From<Accumulator>` implementation is generated if the
/// // item is annotated with `#[recallable(impl_from)]`. For derived implementations, mark
/// // non-state fields with `#[recallable(skip)]` (and add `#[serde(skip)]` as needed when
/// // using serde).
/// // For `#[recallable]` fields, the derived `From` impl also requires
/// // `<FieldType as Recallable>::Memento: From<FieldType>`.
///
/// #[derive(PartialEq, Deserialize)]
/// pub struct AccumulatorMemento<T> {
///     prev_control_signal: T,
///     accumulated: u32,
/// }
///
/// impl<T> Recallable for Accumulator<T> {
///     type Memento = AccumulatorMemento<T>;
/// }
///
/// impl<T> From<Accumulator<T>> for AccumulatorMemento<T> {
///     fn from(acc: Accumulator<T>) -> Self {
///         Self {
///             prev_control_signal: acc.prev_control_signal,
///             accumulated: acc.accumulated,
///         }
///     }
/// }
///
/// impl<T> Recall for Accumulator<T> {
///     fn recall(&mut self, memento: Self::Memento) {
///         self.prev_control_signal = memento.prev_control_signal;
///         self.accumulated = memento.accumulated;
///     }
/// }
/// //^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
///
/// fn main() {
///     let accumulator = Accumulator {
///         prev_control_signal: 6,
///         filter: |x: &i32| *x > 300,
///         accumulated: 15,
///     };
///
///     let state_bytes = postcard::to_vec::<_, 128>(&accumulator).unwrap();
///     let accumulator_memento: <Accumulator<i32> as Recallable>::Memento =
///         postcard::from_bytes(&state_bytes).unwrap();
///
///     let mut recovered_accumulator = Accumulator {
///         prev_control_signal: -1,
///         accumulated: 0,
///         ..accumulator
///     };
///
///     recovered_accumulator.recall(accumulator_memento);
///
///     assert_eq!(recovered_accumulator.prev_control_signal, accumulator.prev_control_signal);
///     assert_eq!(recovered_accumulator.accumulated, accumulator.accumulated);
/// }
/// ```
/// Declares the associated memento type.
pub trait Recallable {
    /// The type of memento associated with this structure.
    type Memento;
}

/// A type that can change state by absorbing one companion memento value.
///
/// The meaning of "apply this memento" is type-defined: a [`Recall`] implementation may replace
/// the whole value, merge fields, or selectively update nested state.
///
/// # Example
///
/// ```rust
/// use recallable::{Recall, Recallable};
///
/// struct Settings {
///     volume: u32,
///     brightness: u32,
/// }
///
/// #[derive(Clone, Debug, PartialEq)]
/// struct SettingsMemento {
///     volume: u32,
///     brightness: u32,
/// }
///
/// impl Recallable for Settings {
///     type Memento = SettingsMemento;
/// }
///
/// impl Recall for Settings {
///     fn recall(&mut self, memento: Self::Memento) {
///         self.volume = memento.volume;
///         self.brightness = memento.brightness;
///     }
/// }
///
/// fn main() {
///    let mut settings = Settings { volume: 50, brightness: 70 };
///    let memento = SettingsMemento { volume: 80, brightness: 40 };
///    settings.recall(memento);
///    assert_eq!(settings.volume, 80);
///    assert_eq!(settings.brightness, 40);
/// }
/// ```
pub trait Recall: Recallable {
    /// Applies the given memento to update the structure.
    fn recall(&mut self, memento: Self::Memento);
}

/// A fallible variant of [`Recall`].
///
/// This trait lets you apply a memento with validation and return a custom error
/// if it cannot be applied.
///
/// Every [`Recall`] type already implements `TryRecall` through a blanket impl with
/// [`core::convert::Infallible`] as the error type, so implement `TryRecall` manually only on
/// types that do not implement [`Recall`]. Such a type cannot use `#[recallable_model]` or
/// `#[derive(Recall)]`, and cannot be a `#[recallable]` field of a type that derives `Recall`.
///
/// ## Usage
///
/// ```rust
/// use recallable::{TryRecall, Recallable};
/// use core::fmt;
///
/// #[derive(Debug)]
/// struct Config {
///     concurrency: u32,
/// }
///
/// #[derive(Clone, PartialEq)]
/// struct ConfigMemento {
///     concurrency: u32,
/// }
///
/// #[derive(Debug)]
/// struct RecallError(String);
///
/// impl fmt::Display for RecallError {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         write!(f, "{}", self.0)
///     }
/// }
///
/// impl core::error::Error for RecallError {}
///
/// impl Recallable for Config {
///     type Memento = ConfigMemento;
/// }
///
/// impl From<Config> for ConfigMemento {
///     fn from(c: Config) -> Self {
///         Self { concurrency: c.concurrency }
///     }
/// }
///
/// impl TryRecall for Config {
///     type Error = RecallError;
///
///     fn try_recall(&mut self, memento: Self::Memento) -> Result<(), Self::Error> {
///         if memento.concurrency == 0 {
///             return Err(RecallError("Concurrency must be > 0".into()));
///         }
///         self.concurrency = memento.concurrency;
///         Ok(())
///     }
/// }
///
/// fn main() {
///     let mut config = Config { concurrency: 1 };
///     let valid_memento = ConfigMemento { concurrency: 4 };
///     config.try_recall(valid_memento).unwrap();
///     assert_eq!(config.concurrency, 4);
///
///     let invalid_memento = ConfigMemento { concurrency: 0 };
///     assert!(config.try_recall(invalid_memento).is_err());
/// }
/// ```
pub trait TryRecall: Recallable {
    /// The error type returned when applying a memento fails.
    type Error: core::error::Error + Send + Sync + 'static;

    /// Applies the provided recall to `self`.
    ///
    /// # Errors
    ///
    /// Returns an error if the memento is invalid or cannot be applied.
    #[must_use = "this returns a Result that may contain an error, which should be handled"]
    fn try_recall(&mut self, memento: Self::Memento) -> Result<(), Self::Error>;
}

/// Blanket implementation for all [`Recall`] types, where recalling is
/// infallible.
///
/// Because of this impl, a type that implements [`Recall`] cannot also provide its own
/// [`TryRecall`] implementation (`E0119`). A type that needs validation usually defines its
/// memento and implements [`Recallable`] and [`TryRecall`] by hand, without [`Recall`].
impl<T: Recall> TryRecall for T {
    type Error = core::convert::Infallible;

    #[inline(always)]
    fn try_recall(&mut self, memento: Self::Memento) -> Result<(), Self::Error> {
        self.recall(memento);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[cfg(test)]
    extern crate std;

    use std::collections::HashMap;

    use super::{Recall, Recallable};

    // These are test-only smoke impls for path-shaped container fields. They intentionally use
    // whole-value replacement semantics; integration tests cover alternate container semantics.
    impl<T> Recallable for Option<T> {
        type Memento = Self;
    }

    impl<T> Recall for Option<T> {
        fn recall(&mut self, memento: Self::Memento) {
            *self = memento;
        }
    }

    impl<K, V, S> Recallable for HashMap<K, V, S> {
        type Memento = Self;
    }

    impl<K, V, S> Recall for HashMap<K, V, S> {
        fn recall(&mut self, memento: Self::Memento) {
            *self = memento;
        }
    }

    #[derive(Clone, Debug, PartialEq, crate::Recallable, crate::Recall)]
    struct GenericInner<T> {
        value: T,
    }

    #[derive(Clone, Debug, PartialEq, crate::Recallable, crate::Recall)]
    struct OptionOuter {
        #[recallable]
        value: Option<u32>,
    }

    #[derive(Clone, Debug, PartialEq, crate::Recallable, crate::Recall)]
    struct GenericOuter {
        #[recallable]
        value: GenericInner<u32>,
    }

    #[derive(Clone, Debug, PartialEq, crate::Recallable, crate::Recall)]
    struct HashMapOuter {
        #[recallable]
        value: HashMap<u8, u32>,
    }

    #[test]
    fn option_smoke_impl_replaces_value() {
        let mut value = Some(1u32);
        <Option<u32> as Recall>::recall(&mut value, None);
        assert_eq!(value, None);
    }

    #[test]
    fn hash_map_smoke_impl_replaces_value() {
        let mut value = HashMap::from([(1u8, 10u32)]);
        <HashMap<u8, u32> as Recall>::recall(&mut value, HashMap::from([(2u8, 20u32)]));
        assert_eq!(value, HashMap::from([(2u8, 20u32)]));
    }

    #[test]
    fn derive_accepts_raw_option_paths() {
        let _: fn(&mut OptionOuter, <OptionOuter as Recallable>::Memento) =
            <OptionOuter as Recall>::recall;
    }

    #[test]
    fn derive_accepts_parameterized_path_types() {
        let _: fn(&mut GenericOuter, <GenericOuter as Recallable>::Memento) =
            <GenericOuter as Recall>::recall;
    }

    #[test]
    fn derive_accepts_raw_hash_map_paths() {
        let _: fn(&mut HashMapOuter, <HashMapOuter as Recallable>::Memento) =
            <HashMapOuter as Recall>::recall;
    }
}
