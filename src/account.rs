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
    use rust_decimal::dec;

    fn check_invariants(account: &Account) {
        assert_eq!(account.available(), account.total() - account.held());
        assert_eq!(account.held(), account.total() - account.available());
        assert_eq!(account.total(), account.available() + account.held());
    }

    fn check_balances(account: &Account, available: Decimal, held: Decimal, total: Decimal) {
        assert_eq!(account.available(), available);
        assert_eq!(account.held(), held);
        assert_eq!(account.total(), total);
    }

    fn checked_deposit(
        account: &mut Account,
        tx: u32,
        amount: Decimal,
        available: Decimal,
        held: Decimal,
        total: Decimal,
    ) {
        account.handle_deposit(TransactionId(tx), amount);
        check_invariants(&account);
        check_balances(&account, available, held, total);
    }

    fn checked_withdrawal(
        account: &mut Account,
        tx: u32,
        amount: Decimal,
        available: Decimal,
        held: Decimal,
        total: Decimal,
    ) {
        account.handle_withdrawal(TransactionId(tx), amount);
        check_invariants(&account);
        check_balances(&account, available, held, total);
    }

    fn checked_dispute(
        account: &mut Account,
        tx: u32,
        available: Decimal,
        held: Decimal,
        total: Decimal,
    ) {
        account.handle_dispute(TransactionId(tx));
        check_invariants(&account);
        check_balances(&account, available, held, total);
    }

    fn checked_resolve(
        account: &mut Account,
        tx: u32,
        available: Decimal,
        held: Decimal,
        total: Decimal,
    ) {
        account.handle_resolve(TransactionId(tx));
        check_invariants(&account);
        check_balances(&account, available, held, total);
    }

    fn checked_chargeback(
        account: &mut Account,
        tx: u32,
        available: Decimal,
        held: Decimal,
        total: Decimal,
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
        checked_deposit(&mut account, 1, dec!(1.5), dec!(1.5), dec!(0), dec!(1.5));
        checked_deposit(&mut account, 2, dec!(2.5), dec!(4), dec!(0), dec!(4));
        // check duplicate transaction
        checked_deposit(&mut account, 2, dec!(2.5), dec!(4), dec!(0), dec!(4));
    }

    #[test]
    fn test_withdrawal() {
        let mut account = Account::default();
        // check empty balance withdrawal
        checked_withdrawal(&mut account, 1, dec!(1.5), dec!(0), dec!(0), dec!(0));
        checked_deposit(&mut account, 2, dec!(2.5), dec!(2.5), dec!(0), dec!(2.5));
        checked_withdrawal(&mut account, 3, dec!(0.5), dec!(2.0), dec!(0), dec!(2.0));
        checked_withdrawal(&mut account, 4, dec!(1.5), dec!(0.5), dec!(0), dec!(0.5));
        // check duplicate transaction
        checked_withdrawal(&mut account, 4, dec!(1.5), dec!(0.5), dec!(0), dec!(0.5));
        // check insufficient available balance withdrawal
        checked_withdrawal(&mut account, 5, dec!(1), dec!(0.5), dec!(0), dec!(0.5));
    }

    #[test]
    fn test_dispute() {
        let mut account = Account::default();
        checked_deposit(&mut account, 1, dec!(3.3), dec!(3.3), dec!(0), dec!(3.3));
        checked_deposit(&mut account, 2, dec!(0.3), dec!(3.6), dec!(0), dec!(3.6));
        checked_dispute(&mut account, 2, dec!(3.3), dec!(0.3), dec!(3.6));
        // check duplicate dispute
        checked_dispute(&mut account, 2, dec!(3.3), dec!(0.3), dec!(3.6));
        // check dispute for a tx which doesn't exist
        checked_dispute(&mut account, 3, dec!(3.3), dec!(0.3), dec!(3.6));
        checked_withdrawal(&mut account, 3, dec!(0.5), dec!(2.8), dec!(0.3), dec!(3.1));
        // check insufficient available balance withdrawal
        checked_withdrawal(&mut account, 4, dec!(3), dec!(2.8), dec!(0.3), dec!(3.1));
        // check negative available balance
        checked_dispute(&mut account, 1, dec!(-0.5), dec!(3.6), dec!(3.1));
    }

    #[test]
    fn test_resolve() {
        let mut account = Account::default();
        checked_deposit(&mut account, 1, dec!(3.3), dec!(3.3), dec!(0), dec!(3.3));
        checked_deposit(&mut account, 2, dec!(0.3), dec!(3.6), dec!(0), dec!(3.6));
        checked_dispute(&mut account, 1, dec!(0.3), dec!(3.3), dec!(3.6));
        checked_resolve(&mut account, 1, dec!(3.6), dec!(0), dec!(3.6));
        // check duplicate resolve
        checked_resolve(&mut account, 1, dec!(3.6), dec!(0), dec!(3.6));
        // check duplicate (now resolved) dispute
        checked_dispute(&mut account, 1, dec!(3.6), dec!(0), dec!(3.6));
        // check dispute which doesn't exist
        checked_resolve(&mut account, 2, dec!(3.6), dec!(0), dec!(3.6));
        // check withdrawal after dispute is resolved
        checked_withdrawal(&mut account, 3, dec!(3), dec!(0.6), dec!(0), dec!(0.6));
        assert!(!account.locked());
    }

    #[test]
    fn test_chargeback_success() {
        let mut account = Account::default();
        checked_deposit(&mut account, 1, dec!(3.3), dec!(3.3), dec!(0), dec!(3.3));
        checked_deposit(&mut account, 2, dec!(0.3), dec!(3.6), dec!(0), dec!(3.6));
        checked_dispute(&mut account, 1, dec!(0.3), dec!(3.3), dec!(3.6));
        checked_chargeback(&mut account, 1, dec!(0.3), dec!(0), dec!(0.3));
        // check duplicate chargeback
        checked_chargeback(&mut account, 1, dec!(0.3), dec!(0), dec!(0.3));
        // check resolve after chargeback
        checked_resolve(&mut account, 1, dec!(0.3), dec!(0), dec!(0.3));
        // check duplicate (now charged back) dispute
        checked_dispute(&mut account, 1, dec!(0.3), dec!(0), dec!(0.3));
        // check dispute which doesn't exist
        checked_chargeback(&mut account, 2, dec!(0.3), dec!(0), dec!(0.3));
        assert!(account.locked());
    }

    #[test]
    fn test_chargeback_failure() {
        let mut account = Account::default();
        checked_deposit(&mut account, 1, dec!(4.4), dec!(4.4), dec!(0), dec!(4.4));
        checked_withdrawal(&mut account, 2, dec!(1), dec!(3.4), dec!(0), dec!(3.4));
        checked_dispute(&mut account, 1, dec!(-1), dec!(4.4), dec!(3.4));
        checked_chargeback(&mut account, 1, dec!(-1), dec!(4.4), dec!(3.4));
        assert!(account.locked());
    }

    #[test]
    fn test_locked_account() {
        let mut account = Account::default();
        checked_deposit(&mut account, 1, dec!(5.5), dec!(5.5), dec!(0), dec!(5.5));
        account.lock_account();
        // can't deposit
        checked_deposit(&mut account, 2, dec!(3), dec!(5.5), dec!(0), dec!(5.5));
        // can't withdraw
        checked_withdrawal(&mut account, 3, dec!(3), dec!(5.5), dec!(0), dec!(5.5));
        // dispute is still possible
        checked_dispute(&mut account, 1, dec!(0), dec!(5.5), dec!(5.5));
        // resolve is still possible
        checked_resolve(&mut account, 1, dec!(5.5), dec!(0), dec!(5.5));
    }
}
