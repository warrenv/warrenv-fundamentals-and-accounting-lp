use crate::tx::Tx;
use crate::ApplicationError;
use std::collections::HashMap;

/// A type for managing accounts and their current currency balance
#[derive(Debug)]
pub struct Accounts {
    // Add a property `accounts` here
    accounts: HashMap<String, u64>,
}

impl Accounts {
    /// Returns an empty instance of the [`Accounts`] type
    pub fn new() -> Self {
        Accounts {
            accounts: Default::default(),
        }
    }

    /// Either deposits the `amount` provided into the `signer` account or adds the amount to the existing account.
    /// # Errors
    /// Attempted overflow
    pub fn deposit(&mut self, signer: &str, amount: u64) -> Result<Tx, ApplicationError> {
        if let Some(account) = self.accounts.get_mut(signer) {
            (*account)
                .checked_add(amount)
                .and_then(|r| {
                    *account = r;
                    Some(r)
                })
                .ok_or(ApplicationError::AccountOverFunded(
                    signer.to_string(),
                    amount,
                ))
                // Using map() here is an easy way to only manipulate the non-error result
                .map(|_| Tx::Deposit {
                    account: signer.to_string(),
                    amount,
                })
        } else {
            self.accounts.insert(signer.to_string(), amount);
            Ok(Tx::Deposit {
                account: signer.to_string(),
                amount,
            })
        }
    }

    /// Withdraws the `amount` from the `signer` account.
    /// # Errors
    /// Attempted overflow
    pub fn withdraw(&mut self, signer: &str, amount: u64) -> Result<Tx, ApplicationError> {
        //todo!();
        if let Some(account) = self.accounts.get_mut(signer) {
            (*account)
                .checked_sub(amount)
                .and_then(|r| {
                    *account = r;
                    Some(r)
                })
                .ok_or(ApplicationError::AccountUnderFunded(
                    signer.to_string(),
                    amount,
                ))
                // Using map() here is an easy way to only manipulate the non-error result
                .map(|_| Tx::Withdraw {
                    account: signer.to_string(),
                    amount,
                })
        } else {
            Err(ApplicationError::AccountNotFound(signer.to_string()))
        }
    }

    /// Withdraws the amount from the sender account and deposits it in the recipient account.
    ///
    /// # Errors
    /// The account doesn't exist
    pub fn send(
        &mut self,
        sender: &str,
        recipient: &str,
        amount: u64,
    ) -> Result<(Tx, Tx), ApplicationError> {
        //todo!();
        match self.accounts.get(sender) {
            Some(x) => x,
            None => return Err(ApplicationError::AccountNotFound(sender.to_string())),
        };

        match self.accounts.get(recipient) {
            Some(x) => x,
            None => return Err(ApplicationError::AccountNotFound(recipient.to_string())),
        };

        // TODO: is this really needed? Won't the self.withdraw handle it?
        if !self
            .accounts
            .get(sender)
            .map(|amt| *amt >= amount)
            .unwrap_or(false)
        {
            return Err(ApplicationError::AccountUnderFunded(
                sender.to_string(),
                self.accounts.get(sender).map(|amt| *amt).unwrap(),
            ));
        }

        let tx_withdraw = self.withdraw(sender, amount)?;
        self.deposit(recipient, amount)
            .map_err(|e| {
                self.deposit(sender, amount).unwrap();
                e
            })
            .map(|tx_deposit| (tx_withdraw, tx_deposit))
    }
}
