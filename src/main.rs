use crate::accounts::Accounts;
use crate::application_error::ApplicationError;
use std::io::{self, Write};

mod accounts;
mod application_error;
mod tx;

fn read_from_stdin(label: &str) -> String {
    let mut buffer = String::new();

    let mut stdout = io::stdout();
    let _ = stdout.write_all(label.as_bytes());
    stdout.flush().unwrap();

    io::stdin().read_line(&mut buffer).unwrap();
    buffer
}

fn read_name(label: &str) -> String {
    let mut name_ok = false;
    let mut name: String = String::new();

    while !name_ok {
        let xx = read_from_stdin(label);
        match xx.trim() {
            "" => {
                println!("Invalid name. Try again.");
            }
            x => {
                name_ok = true;
                name = x.to_string()
            }
        }
    }

    name
}

fn read_amount() -> u64 {
    let mut amount_ok = false;
    let mut amount = 0;

    while !amount_ok {
        match read_from_stdin("Amount: ").trim().parse::<u64>() {
            Ok(x) => {
                amount_ok = true;
                amount = x;
            }
            Err(_) => eprintln!("Bad input. Try again."),
        }
    }

    amount
}

fn main() {
    let mut ledger = Accounts::new();

    loop {
        let raw_input = read_from_stdin("\nAction: ");
        let input = raw_input.trim();

        match input {
            "quit" => break,

            "deposit" => {
                let name = read_name("Name: ");
                let amount = read_amount();

                println!("deposit {} {}", name, amount);
                match ledger.deposit(&name, amount) {
                    Ok(_) => {
                        println!("SUCCESS");
                    }
                    Err(e) => {
                        eprintln!("{:?}", e)
                    }
                };
            }

            "withdraw" => {
                let name = read_name("Name: ");
                let amount = read_amount();

                println!("withdraw {} {}", name, amount);
                match ledger.withdraw(&name, amount) {
                    Ok(_) => {
                        println!("SUCCESS");
                    }
                    Err(e) => {
                        eprintln!("{:?}", e)
                    }
                };
            }

            "send" => {
                let sender = read_name("Sender Name: ");
                let receiver = read_name("Receiver Name: ");
                let amount = read_amount();

                println!("send {} {} {}", sender, receiver, amount);
                match ledger.send(&sender, &receiver, amount) {
                    Ok(_) => {
                        println!("SUCCESS");
                    }
                    Err(e) => {
                        eprintln!("{:?}", e)
                    }
                };
            }

            "print" => println!("{:?}", ledger),

            _ => eprintln!("Command '{}' not found.", input),
        }
    }

    // println!("Hello, accounting world!");

    // // We are using simple &str instances as keys
    // // for more sophisticated keys (e.g. hashes)
    // // the data type could remain the same
    // let bob = "bob";
    // let alice = "alice";
    // let charlie = "charlie";
    // let initial_amount = 100;

    // // Creates the basic ledger and a tx log container
    // let mut ledger = Accounts::new();
    // let mut tx_log = vec![];

    // // Deposit an amount to each account
    // for signer in &[bob, alice, charlie] {
    //     let status = ledger.deposit(*signer, initial_amount);
    //     println!("Depositing {} for {}: {:?}", signer, initial_amount, status);
    //     // Add the resulting transaction to a list of transactions
    //     // .unwrap() will crash the program if the status is an error.
    //     tx_log.push(status.unwrap());
    // }

    // // Send currency from one account (bob) to the other (alice)
    // let send_amount = 10_u64;
    // let status = ledger.send(bob, alice, send_amount);
    // println!(
    //     "Sent {} from {} to {}: {:?}",
    //     send_amount, bob, alice, status
    // );

    // // Add both transactions to the transaction log
    // let (tx1, tx2) = status.unwrap();
    // tx_log.push(tx1);
    // tx_log.push(tx2);

    // // Withdraw everything from the accounts
    // let tx = ledger.withdraw(charlie, initial_amount).unwrap();
    // tx_log.push(tx);
    // let tx = ledger
    //     .withdraw(alice, initial_amount + send_amount)
    //     .unwrap();
    // tx_log.push(tx);

    // // Here we are withdrawing too much and there won't be a transaction
    // println!(
    //     "Withdrawing {} from {}: {:?}",
    //     initial_amount,
    //     bob,
    //     ledger.withdraw(bob, initial_amount)
    // );
    // // Withdrawing the expected amount results in a transaction
    // let tx = ledger.withdraw(bob, initial_amount - send_amount).unwrap();
    // tx_log.push(tx);

    // // {:?} prints the Debug implementation, {:#?} pretty-prints it
    // println!("Ledger empty: {:?}", ledger);
    // println!("The TX log: {:#?}", tx_log);
}
