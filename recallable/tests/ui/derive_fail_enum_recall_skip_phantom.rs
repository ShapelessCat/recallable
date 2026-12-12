use core::marker::PhantomData;

use recallable::{Recall, Recallable};

#[derive(Recallable, Recall)]
enum SkippedPhantomDataEnum {
    Variant(#[recallable(skip)] PhantomData<u8>),
}

#[derive(Recallable, Recall)]
enum RelativeCorePath {
    Variant(#[recallable(skip)] core::marker::PhantomData<u8>),
}

#[recallable::recallable_model]
enum RelativeStdPath {
    Variant(#[recallable(skip)] std::marker::PhantomData<u8>),
}

fn main() {}
