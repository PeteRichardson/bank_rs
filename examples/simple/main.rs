use bank_rs::bank::Bank;
use rust_decimal::Decimal;

fn main() {
    let mut a_bank = Bank::new("pete's bank");

    let checking_id = a_bank.create_account(Decimal::from(100));
    let savings_id = a_bank.create_account(Decimal::from(1000));

    println!("{}", a_bank);
    for s in a_bank.summaries() {
        println!("{}", s);
    }

    a_bank.deposit(checking_id, Decimal::from(50)).unwrap();
    a_bank.withdraw(savings_id, Decimal::from(200)).unwrap();

    println!("\nAfter transactions:");
    for s in a_bank.summaries() {
        println!("{}", s);
    }
}
