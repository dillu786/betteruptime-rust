
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateWebsiteInput{
   pub url: String
}

#[derive(Deserialize)]
pub struct CreateUserInput{
   pub username: String,
   pub password: String
}

