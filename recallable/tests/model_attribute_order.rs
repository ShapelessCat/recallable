//! Item-level `#[recallable(...)]` helpers written after `#[recallable_model]` must end up
//! after the derive it injects, or rustc rejects them with `legacy_derive_helpers`.

use recallable::{Recall, Recallable, recallable_model};

#[recallable_model]
#[recallable(skip_memento_default_derives)]
#[derive(Debug, PartialEq)]
struct PlainHelper {
    value: u32,
}

type PlainHelperMemento = <PlainHelper as Recallable>::Memento;

#[test]
fn item_helper_after_recallable_model_is_accepted() {
    let mut target = PlainHelper { value: 0 };

    target.recall(PlainHelperMemento { value: 7 });

    assert_eq!(target, PlainHelper { value: 7 });
}

#[recallable_model]
#[cfg_attr(all(), recallable(skip_memento_default_derives))]
#[derive(Debug, PartialEq)]
struct CfgAttrHelper {
    value: u32,
}

type CfgAttrHelperMemento = <CfgAttrHelper as Recallable>::Memento;

#[test]
fn item_helper_inside_cfg_attr_is_accepted() {
    let mut target = CfgAttrHelper { value: 0 };

    target.recall(CfgAttrHelperMemento { value: 3 });

    assert_eq!(target, CfgAttrHelper { value: 3 });
}
