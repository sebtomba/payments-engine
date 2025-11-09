use clap::Parser;
use payments_engine::PaymentsEngine;
use std::process::exit;

fn main() {
    let engine = PaymentsEngine::parse();
    if let Err(error) = engine.run() {
        eprintln!("{}", error);
        exit(1);
    }
}
