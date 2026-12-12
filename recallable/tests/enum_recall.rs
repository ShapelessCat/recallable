#![deny(dead_code)]
#![deny(clippy::redundant_field_names)]

use core::marker::PhantomData;

use recallable::{Recall, Recallable};

#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
enum AssignmentOnlyEnum<T, const N: usize> {
    #[allow(dead_code)]
    Idle,
    Loading(T),
    Ready {
        bytes: [u8; 2],
        version: u8,
        #[recallable(skip)]
        marker: ::core::marker::PhantomData<[(); N]>,
    },
}

type AssignmentOnlyMemento = <AssignmentOnlyEnum<u32, 2> as Recallable>::Memento;

#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
enum ExplicitSkippedPhantomEnum<T> {
    Idle,
    Ready {
        #[recallable(skip)]
        marker: ::std::marker::PhantomData<T>,
        value: u8,
    },
}

type ExplicitSkippedPhantomMemento = <ExplicitSkippedPhantomEnum<u32> as Recallable>::Memento;

#[test]
fn test_assignment_only_enum_recall_switches_to_tuple_variant() {
    let mut state = AssignmentOnlyEnum::<u32, 2>::Idle;
    state.recall(AssignmentOnlyMemento::Loading(7));
    assert_eq!(state, AssignmentOnlyEnum::Loading(7));
}

#[test]
fn test_assignment_only_enum_recall_switches_to_named_variant() {
    let mut state = AssignmentOnlyEnum::<u32, 2>::Loading(1);
    state.recall(AssignmentOnlyMemento::Ready {
        bytes: [4, 5],
        version: 9,
    });
    assert_eq!(
        state,
        AssignmentOnlyEnum::Ready {
            bytes: [4, 5],
            version: 9,
            marker: PhantomData,
        }
    );
}

#[test]
fn test_assignment_only_enum_recall_accepts_explicit_skipped_phantom_field() {
    let mut state = ExplicitSkippedPhantomEnum::<u32>::Idle;
    state.recall(ExplicitSkippedPhantomMemento::Ready { value: 7 });
    assert_eq!(
        state,
        ExplicitSkippedPhantomEnum::Ready {
            marker: PhantomData,
            value: 7,
        }
    );
}

#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
enum VariantNamedMemento {
    Memento(u8),
    Idle,
}

type VariantNamedMementoMemento = <VariantNamedMemento as Recallable>::Memento;

#[test]
fn test_enum_recall_supports_variant_named_memento() {
    let mut state = VariantNamedMemento::Idle;
    state.recall(VariantNamedMementoMemento::Memento(3));
    assert_eq!(state, VariantNamedMemento::Memento(3));
}

#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
enum WithOwnInherentMethods {
    #[allow(dead_code)]
    Idle,
    Ready(u8),
}

impl WithOwnInherentMethods {
    /// Generated recall code must not add inherent methods that could collide with these.
    fn __recallable_restore_from_memento(&self) -> u8 {
        match self {
            Self::Idle => 0,
            Self::Ready(value) => *value,
        }
    }
}

#[test]
fn test_enum_recall_adds_no_inherent_methods() {
    let mut state = WithOwnInherentMethods::Idle;
    state.recall(<WithOwnInherentMethods as Recallable>::Memento::Ready(5));
    assert_eq!(state.__recallable_restore_from_memento(), 5);
}

#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
enum BoundedGenericEnum<'a, T: Clone + 'a, const N: usize = 2>
where
    T: Default,
{
    Value(T),
    #[allow(dead_code)]
    Bytes {
        bytes: [u8; 2],
        #[recallable(skip)]
        len: ::core::marker::PhantomData<[(); N]>,
    },
    #[allow(dead_code)]
    Marker(#[recallable(skip)] ::core::marker::PhantomData<&'a T>),
}

#[test]
fn test_enum_recall_with_lifetime_bounds_and_const_default() {
    let mut state = BoundedGenericEnum::<'static, u16>::Marker(PhantomData);
    state.recall(<BoundedGenericEnum<'static, u16> as Recallable>::Memento::Value(9));
    assert_eq!(state, BoundedGenericEnum::Value(9));
}

/// A user type that shares the generic prefix of the generated memento alias.
#[derive(Clone, Debug, PartialEq)]
struct __RecallableMemento(u16);

impl From<__RecallableMemento> for u16 {
    fn from(value: __RecallableMemento) -> Self {
        value.0
    }
}

/// The where clause is copied into the generated `Recall` block, next to the alias.
#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
enum UsesAliasLikeName<T>
where
    T: From<__RecallableMemento>,
{
    Value(T),
}

#[test]
fn test_enum_recall_does_not_shadow_user_types_in_where_clause() {
    let mut state = UsesAliasLikeName::<u16>::Value(__RecallableMemento(1).into());
    state.recall(<UsesAliasLikeName<u16> as Recallable>::Memento::Value(2));
    assert_eq!(state, UsesAliasLikeName::Value(2));
}
