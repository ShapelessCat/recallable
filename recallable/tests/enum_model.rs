#![cfg(feature = "serde")]
#![deny(clippy::redundant_field_names)]

use recallable::{Recall, Recallable, recallable_model};

#[recallable_model]
#[derive(Clone, Debug, PartialEq)]
enum ModelEnum {
    Idle,
    Ready { value: u32, label: String },
    Marker(#[recallable(skip)] ::std::marker::PhantomData<u8>),
}

#[test]
fn test_recallable_model_supports_assignment_only_enums() {
    let expected = ModelEnum::Ready {
        value: 7,
        label: "ok".to_string(),
    };
    let json = serde_json::to_string(&expected).unwrap();
    let memento: <ModelEnum as Recallable>::Memento = serde_json::from_str(&json).unwrap();

    let mut actual = ModelEnum::Idle;
    actual.recall(memento);

    assert_eq!(actual, expected);
}

#[test]
fn model_restores_variant_with_only_a_skipped_marker() {
    type Snapshot = <ModelEnum as Recallable>::Memento;
    let mut state = ModelEnum::Idle;
    state.recall(Snapshot::Marker);
    assert_eq!(state, ModelEnum::Marker(::std::marker::PhantomData));
}
