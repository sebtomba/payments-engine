# Payments-Engine exercise

This Rust crate implements a basic payment engine as a practice exercise.
The records are read from a CSV file, processed, and then a report is printed to standard output.

## Invariants

The application maintains accounts with amounts, which must satisfy the following invariants:

1. `available` = `total` - `held`
2. `held` = `total` - `available`
3. `total` = `available` + `held`

## Assumptions

1. The engine can hold all accounts in memory, including `deposit`, `withdrawal` and `dispute` data.
2. Only deposit transactions can be disputed. This follows from the invariants.
3. After an account has been marked as locked, all further deposits and withdrawals are ignored.
4. A locked account can still process disputes, resolves and chargebacks.
5. The `available` amount can become negative when the sum of held accounts is greater than the `total`.
6. The `held` and `total` amounts can never become negative.
7. A chargeback can fail due to an insufficient `available` amount. In that case the dispute can't be resolved.
8. The account gets locked even when the chargeback can't be executed due to insufficient funds.
9. All duplicate transactions (deposits and withdrawals) must be ignored.
10. A transaction can be disputed only once.
11. Amounts in csv record with a greater precision than 4 must be rounded to four places past the decimal.

## Note

The `amount` column for `dispute`, `resolve` and `chargeback` records is empty.
However, the parser expects a trailing comma after the `tx` column.
Otherwise, the csv record line will be considered malformed and will be ignored.

## Running

```shell
$ cargo run -- transactions.csv > accounts.csv

```

## Tests

The `account` module contains several unit test, which test the handling of all transaction types.
On the other hand, there are also integration tests which are using the example files in `tests/data`.

```shell
$ cargo test

```
