use recallable::Recallable;

#[derive(Recallable)]
enum State {
    #[recallable(impl_from)]
    Ready(u8),
    Idle,
}

fn main() {}
