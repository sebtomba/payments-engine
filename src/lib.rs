use crate::account::Account;
use crate::types::{Record, RecordType, Report};
use clap::Parser;
use std::collections::HashMap;
use std::path::PathBuf;

pub mod account;
pub mod types;

const PRECISION: u32 = 4;

#[derive(Parser, Debug)]
pub struct PaymentsEngine {
    #[clap(help = "Path to the csv input file")]
    csv_path: PathBuf,
}

impl PaymentsEngine {
    pub fn run(self) -> Result<(), anyhow::Error> {
        execute(self.csv_path, std::io::stdout())
    }
}

pub fn execute<W: std::io::Write>(csv_path: PathBuf, out: W) -> Result<(), anyhow::Error> {
    let file = std::fs::File::open(csv_path)?;
    let mut accounts = HashMap::new();
    // the CSV reader is buffered automatically, no need to use io::BufReader here
    let mut rdr = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .flexible(true)
        .from_reader(file);

    for result in rdr.deserialize::<Record>() {
        match result {
            Ok(record) => {
                let account = accounts
                    .entry(record.client)
                    .or_insert(Account::new(record.client));
                match record.record_type {
                    RecordType::Deposit => {
                        account.handle_deposit(record.tx, record.amount.round_dp(PRECISION))
                    }
                    RecordType::Withdrawal => {
                        account.handle_withdrawal(record.tx, record.amount.round_dp(PRECISION))
                    }
                    RecordType::Dispute => account.handle_dispute(record.tx),
                    RecordType::Resolve => account.handle_resolve(record.tx),
                    RecordType::Chargeback => account.handle_chargeback(record.tx),
                }
            }
            Err(e) => eprintln!("{}", e),
        }
    }

    let mut wtr = csv::Writer::from_writer(out);
    for account in accounts.values() {
        wtr.serialize(Report::from(account))?;
    }
    wtr.flush()?;

    Ok(())
}
