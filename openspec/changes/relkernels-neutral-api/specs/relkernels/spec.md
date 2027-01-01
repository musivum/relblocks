# Spec Delta

## ADDED Requirements

### Requirement: Names of no database
The names of the public API, the names of parameters among them, SHALL
come from Rust's types, their widths or what the item does, and SHALL
hold no name that one database gives a type. An error of a result out of
range, [`ArithmeticError`](../../../crates/relkernels/src/ops.rs), SHALL
name in its text Rust's type whose range the result passes.

#### Scenario: The listing of the public API
- **WHEN** the listing of the crate's public API is searched, in any
  case, for the names of PostgreSQL's types that the check holds
- **THEN** none is found
- **Verified by:**
  `.github/scripts/check-specs.sh::a database's name of a type`

#### Scenario: The texts of the errors of integers
- **WHEN** the arithmetic of `i32` passes its range in a selected row
  without NULL, and the errors of the ranges of `i16`, `i32` and `i64`
  and of a zero divisor are shown
- **THEN** the call fails with the error of an `i32`, and the texts are
  "i16 out of range", "i32 out of range", "i64 out of range" and
  "division by zero"
- **Verified by:**
  `crates/relkernels/tests/arith.rs::semantics_follow_postgresql_int4`;
  `crates/relkernels/tests/source.rs::an_error_of_arithmetic_fails_the_call_with_its_text`
