use bank_rs::account::Account;
use bank_rs::bank::Bank;
use rust_decimal::Decimal;

fn main() {
    let mut a_bank = Bank::new("pete's bank");

    let checking = Account::new(56.into(), Decimal::from(100));
    let savings = Account::new(132.into(), Decimal::from(1000));
    a_bank.add_account(checking);
    a_bank.add_account(savings);
    println!("{}", a_bank);
    for account in &a_bank.accounts {
        println!("{}", account);
    }
}
