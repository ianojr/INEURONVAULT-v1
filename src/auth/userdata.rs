
use std::collections::HashMap;
use crate::auth::model::NewAccount;
use super::*;

fn save_new_user () -> HashMap<String, String>{

    let new_account = NewAccount::new_user();
    let mut user_account = HashMap::new();

    user_account.insert("account_id".to_string(), new_account.account_id.to_string());
    user_account.insert("uuid".to_string(), new_account.uuid.to_string());
    user_account.insert("first_name".to_string(), new_account.first_name.to_string());
    user_account.insert("last_name".to_string(), new_account.last_name.to_string());
    user_account.insert("gender".to_string(), new_account.gender.to_string());
    user_account.insert("email".to_string(), new_account.email.to_string());
    user_account.insert("password".to_string(), new_account.password.to_string());
    user_account.insert("created_at".to_string(), new_account.created_at.to_string());

    // println!("NewAccount: {:#?}", new_account);
    user_account
}

pub fn all_saved_users() -> Vec<HashMap<String, String>>{
    let mut users_accounts = Vec::new();
    users_accounts.push(save_new_user());
    println!("{:#?}", users_accounts);
    users_accounts
}