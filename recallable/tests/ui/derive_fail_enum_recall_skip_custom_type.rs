use recallable::{Recall, Recallable};

mod custom {
    pub struct PhantomData;
}

#[derive(Recallable, Recall)]
enum SkippedCustomTypeEnum {
    Variant(#[recallable(skip)] custom::PhantomData),
}

fn main() {}
