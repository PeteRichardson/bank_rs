use bank_rs::account::Account;
use bank_rs::bank::Bank;

fn main() {
    let mut a_bank = Bank::new("pete's bank");

    let checking = Account::new(56.into(), 100.0);
    let savings = Account::new(132.into(), 1000.0);
    a_bank.add_account(checking);
    a_bank.add_account(savings);
    println!("{}", a_bank);
    for account in &a_bank.accounts {
        println!("{}", account);
    }
}
