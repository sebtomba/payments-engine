use crate::types::{ClientId, TransactionId};
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

#[derive(Default, Debug)]
pub struct Account {
    client: ClientId,
    held: Decimal,
    total: Decimal,
    locked: bool,
    deposits: HashMap<TransactionId, Decimal>,
    withdrawals: HashMap<TransactionId, ()>, // the amount is not needed
    disputes: HashMap<TransactionId, bool>,
}

impl Account {
    pub fn new(client: ClientId) -> Self {
        let mut account = Account::default();
        account.client = client;
        account
    }

    pub fn client(&self) -> ClientId {
        self.client
    }

    pub fn available(&self) -> Decimal {
        self.total - self.held
    }

    pub fn held(&self) -> Decimal {
        self.held
    }

    pub fn total(&self) -> Decimal {
        self.total
    }

    pub fn locked(&self) -> bool {
        self.locked
    }

    pub fn lock_account(&mut self) {
        self.locked = true;
    }

    pub fn handle_deposit(&mut self, tx: TransactionId, amount: Decimal) {
        if !self.locked() {
            // avoid duplicate deposits
            if let Entry::Vacant(entry) = self.deposits.entry(tx) {
                entry.insert(amount);
                self.total += amount;
            }
        }
    }

    pub fn handle_withdrawal(&mut self, tx: TransactionId, amount: Decimal) {
        if !self.locked() && self.available() >= amount {
            // avoid duplicate withdrawals
            if let Entry::Vacant(entry) = self.withdrawals.entry(tx) {
                entry.insert(());
                self.total -= amount;
            }
        }
    }

    pub fn handle_dispute(&mut self, tx: TransactionId) {
        // avoid duplicate disputes
        if !self.disputes.contains_key(&tx) {
            if let Some(amount) = self.deposits.get(&tx) {
                self.disputes.insert(tx, false);
                self.held += amount;
            }
        }
    }

    pub fn handle_resolve(&mut self, tx: TransactionId) {
        self.resolve_or_chargeback(tx, false);
    }

    pub fn handle_chargeback(&mut self, tx: TransactionId) {
        self.resolve_or_chargeback(tx, true);
    }

    fn resolve_or_chargeback(&mut self, tx: TransactionId, is_chargeback: bool) {
        if let Entry::Occupied(mut entry) = self.disputes.entry(tx) {
            // if not resolved yet
            if !*entry.get() {
                // this is expected to be always Some
                if let Some(amount) = self.deposits.get(&tx) {
                    if is_chargeback {
                        // resolve the dispute only if there is sufficient total balance
                        if &self.total >= amount {
                            entry.insert(true);
                            self.held -= amount;
                            self.total -= amount;
                        }
                        // lock in either case
                        self.lock_account();
                    } else {
                        // resolve
                        entry.insert(true);
                        self.held -= amount;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn decimal(value: &str) -> Decimal {
        Decimal::from_str(value).unwrap()
    }

    fn check_invariants(account: &Account) {
        assert_eq!(account.available(), account.total() - account.held());
        assert_eq!(account.held(), account.total() - account.available());
        assert_eq!(account.total(), account.available() + account.held());
    }

    fn check_balances(account: &Account, available: &str, held: &str, total: &str) {
        assert_eq!(account.available(), decimal(available));
        assert_eq!(account.held(), decimal(held));
        assert_eq!(account.total(), decimal(total));
    }

    fn checked_deposit(
        account: &mut Account,
        tx: u32,
        amount: &str,
        available: &str,
        held: &str,
        total: &str,
    ) {
        account.handle_deposit(TransactionId(tx), decimal(amount));
        check_invariants(&account);
        check_balances(&account, available, held, total);
    }

    fn checked_withdrawal(
        account: &mut Account,
        tx: u32,
        amount: &str,
        available: &str,
        held: &str,
        total: &str,
    ) {
        account.handle_withdrawal(TransactionId(tx), decimal(amount));
        check_invariants(&account);
        check_balances(&account, available, held, total);
    }

    fn checked_dispute(account: &mut Account, tx: u32, available: &str, held: &str, total: &str) {
        account.handle_dispute(TransactionId(tx));
        check_invariants(&account);
        check_balances(&account, available, held, total);
    }

    fn checked_resolve(account: &mut Account, tx: u32, available: &str, held: &str, total: &str) {
        account.handle_resolve(TransactionId(tx));
        check_invariants(&account);
        check_balances(&account, available, held, total);
    }

    fn checked_chargeback(
        account: &mut Account,
        tx: u32,
        available: &str,
        held: &str,
        total: &str,
    ) {
        account.handle_chargeback(TransactionId(tx));
        check_invariants(&account);
        check_balances(&account, available, held, total);
    }

    #[test]
    fn test_empty_account() {
        let client = ClientId(23);
        let account: Account = Account::new(client);
        check_invariants(&account);
        assert_eq!(account.client(), client);
    }

    #[test]
    fn test_deposit() {
        let mut account = Account::default();
        checked_deposit(&mut account, 1, "1.5", "1.5", "0", "1.5");
        checked_deposit(&mut account, 2, "2.5", "4", "0", "4");
        // check duplicate transaction
        checked_deposit(&mut account, 2, "2.5", "4", "0", "4");
    }

    #[test]
    fn test_withdrawal() {
        let mut account = Account::default();
        // check empty balance withdrawal
        checked_withdrawal(&mut account, 1, "1.5", "0", "0", "0");
        checked_deposit(&mut account, 2, "2.5", "2.5", "0", "2.5");
        checked_withdrawal(&mut account, 3, "0.5", "2.0", "0", "2.0");
        checked_withdrawal(&mut account, 4, "1.5", "0.5", "0", "0.5");
        // check duplicate transaction
        checked_withdrawal(&mut account, 4, "1.5", "0.5", "0", "0.5");
        // check insufficient available balance withdrawal
        checked_withdrawal(&mut account, 5, "1", "0.5", "0", "0.5");
    }

    #[test]
    fn test_dispute() {
        let mut account = Account::default();
        checked_deposit(&mut account, 1, "3.3", "3.3", "0", "3.3");
        checked_deposit(&mut account, 2, "0.3", "3.6", "0", "3.6");
        checked_dispute(&mut account, 2, "3.3", "0.3", "3.6");
        // check duplicate dispute
        checked_dispute(&mut account, 2, "3.3", "0.3", "3.6");
        // check dispute for a tx which doesn't exist
        checked_dispute(&mut account, 3, "3.3", "0.3", "3.6");
        checked_withdrawal(&mut account, 3, "0.5", "2.8", "0.3", "3.1");
        // check insufficient available balance withdrawal
        checked_withdrawal(&mut account, 4, "3", "2.8", "0.3", "3.1");
        // check negative available balance
        checked_dispute(&mut account, 1, "-0.5", "3.6", "3.1");
    }

    #[test]
    fn test_resolve() {
        let mut account = Account::default();
        checked_deposit(&mut account, 1, "3.3", "3.3", "0", "3.3");
        checked_deposit(&mut account, 2, "0.3", "3.6", "0", "3.6");
        checked_dispute(&mut account, 1, "0.3", "3.3", "3.6");
        checked_resolve(&mut account, 1, "3.6", "0", "3.6");
        // check duplicate resolve
        checked_resolve(&mut account, 1, "3.6", "0", "3.6");
        // check duplicate (now resolved) dispute
        checked_dispute(&mut account, 1, "3.6", "0", "3.6");
        // check dispute which doesn't exist
        checked_resolve(&mut account, 2, "3.6", "0", "3.6");
        // check withdrawal after dispute is resolved
        checked_withdrawal(&mut account, 3, "3", "0.6", "0", "0.6");
        assert!(!account.locked());
    }

    #[test]
    fn test_chargeback_success() {
        let mut account = Account::default();
        checked_deposit(&mut account, 1, "3.3", "3.3", "0", "3.3");
        checked_deposit(&mut account, 2, "0.3", "3.6", "0", "3.6");
        checked_dispute(&mut account, 1, "0.3", "3.3", "3.6");
        checked_chargeback(&mut account, 1, "0.3", "0", "0.3");
        // check duplicate chargeback
        checked_chargeback(&mut account, 1, "0.3", "0", "0.3");
        // check resolve after chargeback
        checked_resolve(&mut account, 1, "0.3", "0", "0.3");
        // check duplicate (now charged back) dispute
        checked_dispute(&mut account, 1, "0.3", "0", "0.3");
        // check dispute which doesn't exist
        checked_chargeback(&mut account, 2, "0.3", "0", "0.3");
        assert!(account.locked());
    }

    #[test]
    fn test_chargeback_failure() {
        let mut account = Account::default();
        checked_deposit(&mut account, 1, "4.4", "4.4", "0", "4.4");
        checked_withdrawal(&mut account, 2, "1", "3.4", "0", "3.4");
        checked_dispute(&mut account, 1, "-1", "4.4", "3.4");
        checked_chargeback(&mut account, 1, "-1", "4.4", "3.4");
        assert!(account.locked());
    }

    #[test]
    fn test_locked_account() {
        let mut account = Account::default();
        checked_deposit(&mut account, 1, "5.5", "5.5", "0", "5.5");
        account.lock_account();
        // can't deposit
        checked_deposit(&mut account, 2, "3", "5.5", "0", "5.5");
        // can't withdraw
        checked_withdrawal(&mut account, 3, "3", "5.5", "0", "5.5");
        // dispute is still possible
        checked_dispute(&mut account, 1, "0", "5.5", "5.5");
        // resolve is still possible
        checked_resolve(&mut account, 1, "5.5", "0", "5.5");
    }
}
