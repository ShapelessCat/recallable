use recallable::Recallable;

#[derive(serde::Serialize, Recallable)]
struct Model {
    #[serde(rename = "wire")]
    value: u8,
}

fn main() {}
