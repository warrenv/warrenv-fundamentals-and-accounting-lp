/// An application-specific error type
#[derive(Debug, PartialEq)]
pub enum ApplicationError {
    // Add variants here for account not found, account underfunded and account overfunded
    AccountNotFound(String),
    AccountUnderFunded(String, u64),
    AccountOverFunded(String, u64),
}
