use recallable::recallable_model;

#[recallable_model]
struct Model {
    #[serde(rename = "wire", skip_serializing_if = "Option::is_none")]
    value: Option<u8>,
}

fn main() {}
