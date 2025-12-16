use parking_lot::OnceState::New;
use rocket::tokio;

use crate::auth::{model::Account, processing};
use crate::auth::login::{collect_credentials, verified_user};
use crate::auth::model::NewAccount;
use crate::auth::userdata;
use crate::auth::userdata::all_saved_users;

mod auth;
mod services;

#[tokio::main]
async fn main() {
    let register = verified_user();
    
}
