#[derive(Debug)]
pub enum BankError {
    InsufficientFunds { needed: u64, available: u64 },
    Overflow,
}
