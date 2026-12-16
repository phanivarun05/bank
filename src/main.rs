#[derive(Debug, Copy, Clone)]
enum Transaction {
    Deposit(u64),
    Withdraw(u64,)
}

struct Account {
    id: u32,
    balance: u64,
}

impl Account {
    fn new(id: u32, balance: u64) -> Account {
        Account { id, balance }
    }

    fn deposit(&mut self, amount: u64) -> Option<u64> {
        match self.balance.checked_add(amount) {
            Some(new_balance) => {
                self.balance = new_balance;
                return Some(new_balance);
            }
            None => return None,
        };
    }

    fn withdraw(&mut self, amount: u64) -> Option<u64> {
        match self.balance.checked_sub(amount) {
            Some(rem_balance) => {
                self.balance = rem_balance;
                return Some(rem_balance);
            }
            None => return None,
        };
    }

    fn apply(&mut self, tx: Transaction) -> Option<u64> {
        match tx {
            Transaction::Deposit(amount) => self.deposit(amount),
            Transaction::Withdraw(amount) => self.withdraw(amount),
        }
    }
}

fn main() {
    let mut acc1 = Account::new(21, 100);
    println!("======= Transactions for Account {:?} =======", acc1.id);
    match acc1.deposit(50) {
        Some(rem_balance) => println!("Deposit Success!, Your Remaining Balance is {rem_balance}"),
        None => println!("Failed to Deposit, Balance {:?}", acc1.balance),
    }
    match acc1.withdraw(500) {
        Some(rem_balance) => {
            println!("Withdrawl Success!, Your Remaining Balance is {rem_balance}")
        }
        None => println!("Failed to Withdraw, Balance {:?}", acc1.balance),
    }
    match acc1.withdraw(30) {
        Some(rem_balance) => {
            println!("Withdrawl Success!, Your Remaining balance is {rem_balance}")
        }
        None => println!("Failed to Withdraw, Balance {:?}", acc1.balance),
    }
    match acc1.deposit(u64::MAX) {
        Some(rem_balance) => println!("Deposit Success!, Your Remaining Balance is {rem_balance}"),
        None => println!("Failed to Deposit, Balance {:?}", acc1.balance),
    }

    let transactions  = [
        Transaction::Deposit(30),
        Transaction::Withdraw(12),
        Transaction::Deposit(130),
        Transaction::Withdraw(21),
        Transaction::Withdraw(45),
    ];

    for trx in transactions {
        match acc1.apply(trx) {
            Some(rem_balance) => println!("{:?} Success!, Your Remaining Balance is {rem_balance}", trx),
            None => println!("Failed to {:?}, Balance {:?}", trx, acc1.balance),
        }
    }
}
