use bank_rs::bank::Bank;
use clap::Parser;
use log::LevelFilter;
use rust_decimal::Decimal;

#[derive(Parser)]
#[command(about = "Simple bank example")]
struct Args {
    #[arg(short = 'd', value_name = "LEVEL", default_value = "info")]
    log_level: LevelFilter,
}

// Demonstrates the basic Bank API: creating accounts, depositing, and withdrawing.
// Pass -d <level> (e.g. `-d debug`) to adjust log verbosity.
fn main() {
    let args = Args::parse();

    env_logger::Builder::new()
        .filter_level(args.log_level)
        .format(|buf, record| {
            use std::io::Write;
            let timestamp = buf.timestamp();
            writeln!(buf, "[{}] {}", timestamp, record.args())
        })
        .init();

    let mut a_bank = Bank::new("pete's bank");

    let checking_id = a_bank.create_account("checking", Decimal::from(100));
    let savings_id = a_bank.create_account("savings", Decimal::from(1000));

    a_bank.deposit(checking_id, Decimal::from(50)).unwrap();
    a_bank.withdraw(savings_id, Decimal::from(200)).unwrap();
}
