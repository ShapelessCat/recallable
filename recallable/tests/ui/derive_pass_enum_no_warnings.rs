#![deny(warnings)]

use recallable::{Recall, Recallable};

#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
enum Example<T, const N: usize> {
    Idle,
    Loading(T),
    Ready {
        value: T,
        #[recallable(skip)]
        marker: ::core::marker::PhantomData<[(); N]>,
    },
}

/// An enum without variants: the generated `match` has type `!`.
#[derive(Clone, Debug, PartialEq, recallable::Recallable, recallable::Recall)]
enum Empty {}

#[allow(dead_code)]
fn recall_empty(target: &mut Empty, memento: <Empty as Recallable>::Memento) {
    target.recall(memento);
}

fn main() {
    type Memento = <Example<u8, 1> as Recallable>::Memento;

    let _ = Example::<u8, 1>::Idle;

    let mut state = Example::<u8, 1>::Loading(1);
    state.recall(Memento::Ready {
        value: 2,
    });

    let _ = state;
}
