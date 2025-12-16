use chrono::Utc;
use rocket::tokio::{fs::OpenOptions, io::AsyncWriteExt};
use uuid::Uuid;

use crate::auth::model::{Account, Gender};

impl Account {
    // Create a new User
    pub fn new_account() -> Self {
        let user1 = Self {
            id: 1,
            uuid: String::from(Uuid::new_v4()),
            first_name: String::from("Jane"),
            last_name: String::from("Smith"),
            gender: Gender::Female,
            email: String::from("jane@mail.com"),
            password: sha256::digest(String::from("jane")),
            created_at: Utc::now().to_string(),
        };
        user1
    }

    // Get the created user, Serialize and save them to a json file.
    pub async fn save_account(&self) -> Result<(), Box<dyn std::error::Error>> {

        // Convert the accounts data to pretty json formart
        let pretty_json_account = serde_json::to_string_pretty(self)?;
        // println!("{}", pretty_json);

        let mut data_file = OpenOptions::new()
                .append(true)
                .create(true)
                .open("src/auth/data/user_account_data.json").await?;
            data_file.write_all(pretty_json_account.as_bytes()).await?;
        Ok(())
    }
}