mod bank;
use bank::Account;
use bank::Transaction;
use bank::errors::BankError;

/*#[derive(Debug, Copy, Clone)]
enum Transaction {
    Deposit(u64),
    Withdraw(u64),
}

#[derive(Debug)]
enum BankError {
    InsufficientFunds { needed: u64, available: u64 },
    Overflow,
}

struct Account {
    id: u32,
    balance: u64,
}

impl Account {
    fn new(id: u32, balance: u64) -> Account {
        Account { id, balance }
    }

    fn deposit(&mut self, amount: u64) -> Result<u64, BankError> {
        let new_balance = self
            .balance
            .checked_add(amount)
            .ok_or(BankError::Overflow)?;
        self.balance = new_balance;
        Ok(new_balance)
    }

    fn withdraw(&mut self, amount: u64) -> Result<u64, BankError> {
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

    fn apply(&mut self, tx: Transaction) -> Result<u64, BankError> {
        match tx {
            Transaction::Deposit(amount) => self.deposit(amount),
            Transaction::Withdraw(amount) => self.withdraw(amount),
        }
    }
}*/

fn main() {
    let mut acc1 = Account::new(21, 100);
    println!("======= Transactions for Account {:?} =======", acc1.id);
    match acc1.deposit(50) {
        Ok(rem_balance) => println!("Deposit Success!, Your Remaining Balance is {rem_balance}"),
        Err(e) => println!("Failed to Deposit: {:?}, Balance {:?}", e, acc1.balance),
    }
    match acc1.withdraw(500) {
        Ok(rem_balance) => {
            println!("Withdrawl Success!, Your Remaining Balance is {rem_balance}")
        }
        Err(e) => println!("Failed to Withdraw: {:?}, Balance {:?}", e, acc1.balance),
    }
    match acc1.withdraw(30) {
        Ok(rem_balance) => {
            println!("Withdrawl Success!, Your Remaining balance is {rem_balance}")
        }
        Err(e) => println!("Failed to Withdraw: {:?}, Balance {:?}", e, acc1.balance),
    }
    match acc1.deposit(u64::MAX) {
        Ok(rem_balance) => println!("Deposit Success!, Your Remaining Balance is {rem_balance}"),
        Err(e) => println!("Failed to Deposit: {:?}, Balance {:?}", e, acc1.balance),
    }

    let transactions = [
        Transaction::Deposit(30),
        Transaction::Withdraw(12),
        Transaction::Deposit(130),
        Transaction::Withdraw(21),
        Transaction::Withdraw(45),
    ];

    for trx in transactions {
        match acc1.apply(trx) {
            Ok(rem_balance) => println!(
                "{:?} Success!, Your Remaining Balance is {rem_balance}",
                trx
            ),
            Err(e) => println!(
                "Failed to {:?} due to: {:?}, Balance {:?}",
                trx, e, acc1.balance
            ),
        }
    }
}
