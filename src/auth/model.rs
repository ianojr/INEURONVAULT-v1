use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::{Uuid};


#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
pub enum Gender{
    Male,
    Female,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Account{
    pub id: u64,
    pub uuid: String,
    pub first_name: String,
    pub last_name: String,
    pub gender: Gender,
    pub email: String,
    pub password: String,
    pub created_at: String,
}

#[derive(Debug)]
pub struct NewAccount {
    pub account_id: u64,
    pub uuid: String,
    pub first_name: String,
    pub last_name: String,
    pub gender: String,
    pub email: String,
    pub password: String,
    pub created_at: String,
}


#[derive(Debug)]
pub struct LoginCredentials {
    // pub uuid: String,
    pub email: String,
    pub password: String,
}