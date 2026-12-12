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
