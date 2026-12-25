//! Financial statement classification for model items.

/// The statement or model section to which an item belongs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Statement {
    /// Income statement.
    Income,
    /// Balance sheet.
    Balance,
    /// Cash flow statement.
    CashFlow,
    /// Assumptions and model drivers.
    Assumption,
}
