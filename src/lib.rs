use crate::types::Record;
use clap::Parser;
use std::path::PathBuf;

pub mod account;
pub mod types;

#[derive(Parser, Debug)]
pub struct PaymentsEngine {
    #[clap(help = "Path to the csv input file")]
    csv_path: PathBuf,
}

impl PaymentsEngine {
    pub fn run(self) -> Result<(), anyhow::Error> {
        execute(self.csv_path)
    }
}

fn execute(csv_path: PathBuf) -> Result<(), anyhow::Error> {
    let file = std::fs::File::open(csv_path)?;
    // the CSV reader is buffered automatically, no need to use io::BufReader here
    let mut rdr = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_reader(file);
    for result in rdr.deserialize::<Record>() {
        match result {
            Ok(record) => {
                println!("{:#?}", record);
            }
            Err(e) => eprintln!("{}", e),
        }
    }

    Ok(())
}
