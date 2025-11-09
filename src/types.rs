use rust_decimal::Decimal;
use serde::Deserialize;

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

#[derive(Debug, Deserialize)]
pub struct ClientId(pub u16);

#[derive(Debug, Deserialize)]
pub struct TransactionId(pub u32);
