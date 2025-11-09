use crate::account::Account;
use rust_decimal::Decimal;
use rust_decimal::prelude::Zero;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Deserialize)]
pub struct Record {
    #[serde(rename = "type")]
    pub record_type: RecordType,
    pub client: ClientId,
    pub tx: TransactionId,
    #[serde(deserialize_with = "deserialize_decimal")]
    pub amount: Decimal,
}

// https://users.rust-lang.org/t/need-help-with-serde-deserialize-with/18374
fn deserialize_decimal<'de, D>(deserializer: D) -> Result<Decimal, D::Error>
where
    D: serde::de::Deserializer<'de>,
{
    let s: &str = Deserialize::deserialize(deserializer)?;
    if s.is_empty() {
        Ok(Decimal::zero())
    } else {
        Decimal::from_str(s).map_err(serde::de::Error::custom)
    }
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

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
pub struct Report {
    pub client: ClientId,
    pub available: Decimal,
    pub held: Decimal,
    pub total: Decimal,
    pub locked: bool,
}

impl Report {
    pub fn new(
        client: ClientId,
        available: &str,
        held: &str,
        total: &str,
        locked: bool,
    ) -> Result<Self, rust_decimal::Error> {
        use std::str::FromStr;

        let report = Self {
            client,
            available: Decimal::from_str(available)?,
            held: Decimal::from_str(held)?,
            total: Decimal::from_str(total)?,
            locked,
        };

        Ok(report)
    }
}

impl From<&Account> for Report {
    fn from(value: &Account) -> Self {
        Report {
            client: value.client(),
            available: value.available(),
            held: value.held(),
            total: value.total(),
            locked: value.locked(),
        }
    }
}
