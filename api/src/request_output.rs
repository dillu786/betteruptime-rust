
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct CreateWebsiteOutput{
   pub id : String
}
#[derive(Serialize)]
pub struct CreateUserOutput{
   pub id : String
}

#[derive(Serialize,Deserialize)]
pub struct SigninOutput {
   pub jwt: String
}

#[derive(Serialize)]
pub struct GetWebsiteOutput{
   pub url: String
}

