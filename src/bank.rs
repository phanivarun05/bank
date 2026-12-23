pub mod errors;
use errors::BankError;

#[derive(Debug, Copy, Clone)]
pub enum Transaction {
    Deposit(u64),
    Withdraw(u64),
}

pub struct Account {
    pub id: u32,
    pub balance: u64,
}

impl Account {
    pub fn new(id: u32, balance: u64) -> Account {
        Account { id, balance }
    }

    pub fn deposit(&mut self, amount: u64) -> Result<u64, BankError> {
        let new_balance = self
            .balance
            .checked_add(amount)
            .ok_or(BankError::Overflow)?;
        self.balance = new_balance;
        Ok(new_balance)
    }

    pub fn withdraw(&mut self, amount: u64) -> Result<u64, BankError> {
        let rem_balance = self
            .balance
            .checked_sub(amount)
            .ok_or(BankError::InsufficientFunds {
                needed: amount,
                available: self.balance,
            })?;
        self.balance = rem_balance;
        Ok(rem_balance)
    }

    pub fn apply(&mut self, tx: Transaction) -> Result<u64, BankError> {
        match tx {
            Transaction::Deposit(amount) => self.deposit(amount),
            Transaction::Withdraw(amount) => self.withdraw(amount),
        }
    }
}
