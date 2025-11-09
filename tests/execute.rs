use payments_engine::types::{ClientId, Report};
use std::collections::HashMap;
use std::path::PathBuf;

fn execute(path: &str) -> HashMap<ClientId, Report> {
    let mut buffer = Vec::new();
    payments_engine::execute(PathBuf::from(path), &mut buffer).expect("execute");

    let mut rdr = csv::Reader::from_reader(buffer.as_slice());
    rdr.deserialize::<Report>()
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
        .into_iter()
        .map(|r| (r.client, r))
        .collect::<HashMap<_, _>>()
}

#[test]
fn execute_example() {
    let reports = execute("tests/data/example.csv");
    let client1 = ClientId(1);
    let client2 = ClientId(2);
    let report1 = Report::new(client1, "1.5", "0", "1.5", false).unwrap();
    let report2 = Report::new(client2, "2", "0", "2", false).unwrap();
    assert_eq!(reports.len(), 2);
    assert_eq!(Some(&report1), reports.get(&client1));
    assert_eq!(Some(&report2), reports.get(&client2));
}

#[test]
fn execute_deposit() {
    let reports = execute("tests/data/deposit.csv");
    let client1 = ClientId(1);
    let report1 = Report::new(client1, "4", "0", "4", false).unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(Some(&report1), reports.get(&client1));
}

#[test]
fn execute_withdrawal() {
    let reports = execute("tests/data/withdrawal.csv");
    let client1 = ClientId(1);
    let report1 = Report::new(client1, "0.5", "0", "0.5", false).unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(Some(&report1), reports.get(&client1));
}

#[test]
fn execute_dispute() {
    let reports = execute("tests/data/dispute.csv");
    let client1 = ClientId(1);
    let report1 = Report::new(client1, "-0.5", "3.6", "3.1", false).unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(Some(&report1), reports.get(&client1));
}

#[test]
fn execute_resolve() {
    let reports = execute("tests/data/resolve.csv");
    let client1 = ClientId(1);
    let report1 = Report::new(client1, "0.6", "0", "0.6", false).unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(Some(&report1), reports.get(&client1));
}

#[test]
fn execute_chargeback() {
    let reports = execute("tests/data/chargeback.csv");
    let client1 = ClientId(1);
    let client2 = ClientId(2);
    let report1 = Report::new(client1, "0.3", "0", "0.3", true).unwrap();
    let report2 = Report::new(client2, "-1", "4.4", "3.4", true).unwrap();
    assert_eq!(reports.len(), 2);
    assert_eq!(Some(&report1), reports.get(&client1));
    assert_eq!(Some(&report2), reports.get(&client2));
}
