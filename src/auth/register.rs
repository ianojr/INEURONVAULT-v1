use std::collections::HashMap;
use std::io;
use chrono::Utc;
use uuid::Uuid;
use crate::auth::model::{Gender, NewAccount};

impl NewAccount {
    pub fn new_user() -> Self {

        println!("Now enter the details of the clients bellow!");

        let mut account_id = 0;
        // let mut uuid = String::new();
        let mut first_name = String::new();
        let mut last_name = String::new();
        let mut gender = String::new();
        let mut email = String::new();
        let mut password = String::new();
        // let mut created_at = String::new();

        println!("First name: ");
        io::stdin().read_line(&mut first_name).expect("Failed to read line of the first name!");
        first_name = first_name.trim().to_string();

        println!("Last name: ");
        io::stdin().read_line(&mut last_name).expect("Failed to read line of the last name!");
        last_name = last_name.trim().to_string();

        println!("Email: ");
        io::stdin().read_line(&mut email).expect("Failed to read line of the email!");
        email = email.trim().to_string();


        println!("Gender: ");
        io::stdin().read_line(&mut gender).expect("Failed to read line of the gender!");
        let male = String::from("Male");
        let female = String::from("Female");
        gender = gender.trim().to_string();


        println!("Password: ");
        io::stdin().read_line(&mut password).expect("Failed to read line of the password!");
        password = password.trim().to_string();
        password = sha256::digest(password);

        account_id += 1;
        let uuid = Uuid::new_v4().simple().to_string();
        let created_at = Utc::now().to_string();

        let new_user = Self {
            uuid,
            account_id,
            first_name,
            last_name,
            gender,
            email,
            password,
            created_at,
        };
        new_user
    }
}