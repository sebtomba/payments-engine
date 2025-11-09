use crate::account::Account;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Record {
    #[serde(rename = "type")]
    pub record_type: RecordType,
    pub client: ClientId,
    pub tx: TransactionId,
    #[serde(default)]
    pub amount: Decimal,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordType {
    Deposit,
    Withdrawal,
    Dispute,
    Resolve,
    Chargeback,
}

#[derive(Default, Debug, Eq, PartialEq, Serialize, Deserialize, Copy, Clone, Hash)]
pub struct ClientId(pub u16);

#[derive(Default, Debug, Eq, PartialEq, Serialize, Deserialize, Copy, Clone, Hash)]
pub struct TransactionId(pub u32);

#[derive(Debug, Serialize)]
pub struct Report {
    pub client: ClientId,
    pub available: Decimal,
    pub held: Decimal,
    pub total: Decimal,
    pub locked: bool,
}

impl From<Account> for Report {
    fn from(value: Account) -> Self {
        Report {
            client: value.client(),
            available: value.available(),
            held: value.held(),
            total: value.total(),
            locked: value.locked(),
        }
    }
}
