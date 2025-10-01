
use std::sync::{Arc, Mutex};

use poem::{
    get, handler, http::response, listener::TcpListener, middleware::Tracing, post, web::{Data, Json, Path}, EndpointExt, Route, Server
};
use ::store::schema::website::user_id;
use tokio::io::Join;
use crate::store::Store;
use crate::request_input::*;
use crate::request_output::*;
use store::models::store;
pub mod request_output;
pub mod request_input;

#[handler]
fn get_website(Path(id): Path<String>,Data(s): Data<&Arc<Mutex<Store>>>) -> Json<GetWebsiteOutput> {

   
    let mut locked_s = s.lock().unwrap();
    let website = locked_s.get_website(id).unwrap();
    
    let response = GetWebsiteOutput{
        url: website.url
    };

    Json(response)
}


#[handler]
fn sign_up(Json(data): Json<CreateUserInput>,Data(s): Data<&Arc<Mutex<Store>>>) -> Json<CreateUserOutput>{
   // let mut s = Store:: default().unwrap();
   let mut locked_s = s.lock().unwrap();
    let id = locked_s.singn_up(data.username, data.password).unwrap();

    let response = CreateUserOutput{
        id: id
    };
    Json(response)
}


#[handler]
fn sign_in(Json(data): Json<CreateUserInput>, Data(s):Data<&Arc<Mutex<Store>>>) -> Json<SigninOutput>{

    let mut locked_s = s.lock().unwrap();
    let exists = locked_s.sign_in(data.username, data.password).unwrap();

    let response = SigninOutput{
        jwt: String::from("harkirat")
    };
    Json(response)
}
#[handler]
async fn create_website(Json(data): Json<CreateWebsiteInput>, Data(s):Data<&Arc<Mutex<Store>>>) -> Json<CreateWebsiteOutput> {
    //format!("Creating website: {}", data.url)

    let url = data.url;
    //sqlx  => diesel
    // diesel  => prisma
    let mut locked_s = s.lock().unwrap();
    let website = locked_s.create_website(String::from("asdfasdf"),url).unwrap();
    let output = CreateWebsiteOutput{
        id: website.id
    };

    Json(output)
}

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), std::io::Error> {
    let s = Arc::new(Mutex::new(Store::default().unwrap()));
    let app = Route::new()
    .at("/website/:website_id", get(get_website))
    .at("/website", post(create_website))
    .at("/user/signup",post(sign_up))
    .at("/user/signin",sign_in)
    .data(s);
    Server::new(TcpListener::bind("127.0.0.1:3000")).run(app).await
}


// routing , methods, headers, cookies,