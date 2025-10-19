
#[derive(Debug)]
pub enum FakeData {
    Text(String),
    Number(i32),
    Decimal(f64),
    Bool(bool),
    Empty,
}
