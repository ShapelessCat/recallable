use core::marker::PhantomData;

use recallable::{Recall, Recallable, recallable_model};

mod path_nested {
    #[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
    #[recallable(impl_from)]
    pub(super) struct Leaf {
        pub(super) value: i32,
    }
}

#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
#[recallable(impl_from)]
struct PathWrapper<Leaf> {
    #[recallable]
    leaf: path_nested::Leaf,
    #[recallable(skip)]
    marker: PhantomData<Leaf>,
}

#[recallable_model]
#[recallable(impl_from)]
#[derive(Clone, Debug, PartialEq)]
struct Inner {
    value: i32,
}

#[recallable_model]
#[recallable(impl_from)]
#[derive(Clone, Debug, PartialEq)]
struct Outer<InnerType> {
    #[recallable]
    inner: InnerType,
    extra: u32,
}

#[recallable_model]
#[recallable(impl_from)]
#[derive(Clone, Debug, PartialEq)]
struct TupleOuter<InnerType>(#[recallable] InnerType, u32);

#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
#[recallable(impl_from)]
struct TuplePathWrapper<Leaf>(
    #[recallable] path_nested::Leaf,
    #[recallable(skip)] PhantomData<Leaf>,
);

#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
#[recallable(impl_from)]
struct TupleRetainedMarkerOuter<T, U>(T, #[recallable(skip)] PhantomData<U>)
where
    T: Clone + From<U>;

#[recallable_model]
#[recallable(impl_from)]
#[derive(Clone, Debug, PartialEq)]
struct UnitOuter;

#[recallable_model]
#[recallable(impl_from)]
#[derive(Clone, Debug, PartialEq)]
struct SkipOuter {
    value: i32,
    #[recallable(skip)]
    untouched: u32,
}

#[test]
fn test_from_struct_to_memento() {
    let original = Outer {
        inner: Inner { value: 42 },
        extra: 7,
    };

    let memento: <Outer<Inner> as Recallable>::Memento = original.clone().into();
    let mut target = Outer {
        inner: Inner { value: 0 },
        extra: 0,
    };

    target.recall(memento);
    assert_eq!(target, original);
}

#[test]
fn test_from_tuple_struct_to_memento() {
    let original = TupleOuter(Inner { value: 42 }, 7);
    let memento: <TupleOuter<Inner> as Recallable>::Memento = original.clone().into();
    let mut target = TupleOuter(Inner { value: 0 }, 0);

    target.recall(memento);
    assert_eq!(target, original);
}

#[test]
fn test_from_unit_struct_to_memento() {
    let memento: <UnitOuter as Recallable>::Memento = UnitOuter.into();
    let mut target = UnitOuter;

    target.recall(memento);
    assert_eq!(target, UnitOuter);
}

#[test]
fn test_from_recall_respects_skipped_fields() {
    let original = SkipOuter {
        value: 10,
        untouched: 7,
    };
    let memento: <SkipOuter as Recallable>::Memento = original.into();
    let mut target = SkipOuter {
        value: 0,
        untouched: 99,
    };

    target.recall(memento);
    assert_eq!(target.value, 10);
    assert_eq!(target.untouched, 99);
}

#[test]
fn test_recallable_field_with_multi_segment_path_type() {
    // Regression: `path_nested::Leaf` (multi-segment path) must not be confused with
    // the generic type parameter `T` even when the last segment name matches.
    let original = PathWrapper {
        leaf: path_nested::Leaf { value: 42 },
        marker: PhantomData::<u32>,
    };
    let memento: <PathWrapper<u32> as Recallable>::Memento = original.clone().into();
    let mut target = PathWrapper {
        leaf: path_nested::Leaf { value: 0 },
        marker: PhantomData::<u32>,
    };
    target.recall(memento);
    assert_eq!(target, original);
}

#[test]
fn test_tuple_recallable_field_with_multi_segment_path_type() {
    let original = TuplePathWrapper(path_nested::Leaf { value: 42 }, PhantomData::<u32>);
    let memento: <TuplePathWrapper<u32> as Recallable>::Memento = original.clone().into();
    let mut target = TuplePathWrapper(path_nested::Leaf { value: 0 }, PhantomData::<u32>);

    target.recall(memento);
    assert_eq!(target, original);
}

#[test]
fn test_tuple_from_builds_synthetic_marker_for_retained_skipped_generic() {
    let original = TupleRetainedMarkerOuter("ready".to_string(), PhantomData::<&'static str>);
    let memento: <TupleRetainedMarkerOuter<String, &'static str> as Recallable>::Memento =
        original.clone().into();
    let mut target = TupleRetainedMarkerOuter(String::new(), PhantomData::<&'static str>);

    target.recall(memento);
    assert_eq!(target, original);
}

/// Hand-written `Recallable` whose memento deliberately has no `From<Gauge>`.
#[derive(Clone, Debug, PartialEq)]
struct Gauge {
    level: u32,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
struct GaugeMemento {
    level: u32,
}

impl Recallable for Gauge {
    type Memento = GaugeMemento;
}

impl Recall for Gauge {
    fn recall(&mut self, memento: Self::Memento) {
        self.level = memento.level;
    }
}

/// Without `#[recallable(impl_from)]`, no `From` impl is generated, so the missing
/// `GaugeMemento: From<Gauge>` does not matter. Before `impl_from` became an item-level
/// opt-in, enabling the Cargo feature anywhere in the build broke this derive.
#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
struct Station {
    id: u32,
    #[recallable]
    gauge: Gauge,
}

#[test]
fn test_impl_from_is_opt_in_per_item() {
    type StationMemento = <Station as Recallable>::Memento;

    let mut station = Station {
        id: 1,
        gauge: Gauge { level: 0 },
    };
    station.recall(StationMemento {
        id: 2,
        gauge: GaugeMemento { level: 5 },
    });
    assert_eq!(
        station,
        Station {
            id: 2,
            gauge: Gauge { level: 5 },
        }
    );
}

/// Named struct whose memento needs a synthetic marker: `U` is only reachable through
/// the skipped field and the `T: From<U>` bound.
#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
#[recallable(impl_from)]
struct NamedRetainedMarkerOuter<T, U>
where
    T: Clone + From<U>,
{
    value: T,
    #[recallable(skip)]
    marker: PhantomData<U>,
}

#[test]
fn test_named_from_builds_synthetic_marker_for_retained_skipped_generic() {
    let original = NamedRetainedMarkerOuter::<u64, u32> {
        value: 7,
        marker: PhantomData,
    };
    let memento: <NamedRetainedMarkerOuter<u64, u32> as Recallable>::Memento =
        original.clone().into();
    let mut target = NamedRetainedMarkerOuter::<u64, u32> {
        value: 0,
        marker: PhantomData,
    };

    target.recall(memento);
    assert_eq!(target, original);
}
