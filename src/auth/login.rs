use crate::auth::model::LoginCredentials;
/// The core login flow
/// / 1. Credential collection.
/// / 2. Verification
/// / 3. Proof of Identity.
/// / 4. Session / Token Issuance. -> Logout when the account stays longer for sometimes.
/// / 5. Maybe let the user provide some credentials questions when they forget their credentials.

use crate::auth::userdata::{all_saved_users};
use std::io;
use crate::services::ledger;
use crate::services::ledger::first_deposit;

// get the credentials inputs from the user
pub fn user_credential_input() -> LoginCredentials {

    println!("Log in to your account!");

    let mut email = String::new();
    let mut password = String::new();

    println!("Please enter your email: \n");
    io::stdin().read_line(&mut email).expect("Failed to read line for email login");
    email = email.trim().to_string();

    println!("Please enter your password: \n");
    io::stdin().read_line(&mut password).expect("Failed to read line for password login");
    password = password.trim().to_string();
    password = sha256::digest(password);

    let login_credentials = LoginCredentials {
        email,
        password,
    };
    login_credentials
}


// Get the saved users credentials and check if the user is valid.
pub fn collect_credentials() -> Vec<bool>{
    let saved_credentials = all_saved_users();
    let user_credential = user_credential_input();
    let mut verified = Vec::new();

    for credential in saved_credentials {
        println!("{:#?}", credential);
        // Ensure there is some values on the credential chosen
        let valid_email = match credential.get("email") {
            Some(_) => {
                true
            }
            None => {
                println!("Email not set on the hashmap!");
                false
            }
        };
        let valid_password = match credential.get("password") {
            Some(_) => {
                true
            }
            None => {
                println!("Password not set in the hashmap!");
                false
            }
        };

        if valid_email && valid_password {

            // Check if the email is available.
            let mut email_verified = false;

            if user_credential.email == credential["email"] {
                email_verified = true;
                verified.push(email_verified);
            } else {
                email_verified = false;
                verified.push(email_verified);
            }

            // Check if the password is available
            let mut password_verified = false;
            if user_credential.password == credential["password"] {
                password_verified = true;
                verified.push(password_verified);
            } else {
                password_verified = false;
                verified.push(password_verified);
            }

        }
    }
    //// User is verified when everything returned is true.
    println!("{:?}", verified);
    verified
}


/// Check if the user has been verified
pub fn verified_user() {
    let verified = collect_credentials();
    let verified_status = false;
    if verified.get(0) == Some(&true) && verified.get(1) == Some(&true) {
        println!("Verified successfully!");
        println!("Being redirected!");

        first_deposit()
    }
    else {
        println!("Invalid email or password!");
        let mut trials = 0;
        while trials < 3 {
            println!("Try again!");
            user_credential_input();
            if verified.get(0) == Some(&true) && verified.get(1) == Some(&true) {
                println!("Verified successfully!");
                println!("Being redirected!");

                first_deposit()
            }
            trials += 1;
            println!("Trials Remaining: {}", 3 - trials);
        }
        println!("Try Registering an account!");
    }
}
