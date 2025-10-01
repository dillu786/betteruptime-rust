
use poem::{
    get, handler, listener::TcpListener, middleware::Tracing, post, web::{Json, Path}, EndpointExt, Route, Server
};
use tokio::io::Join;

use crate::request_input::CreateWebsiteInput;
use crate::request_output::CreateWebsiteOutput;
pub mod request_output;
pub mod request_input;

#[handler]
fn get_website(Path(name): Path<String>) -> String {
    format!("Hello, {}!", name)
}

#[handler]
async fn create_website(Json(data): Json<CreateWebsiteInput>) -> Json<CreateWebsiteOutput> {
    //format!("Creating website: {}", data.url)

    let url = data.url;

    let output = CreateWebsiteOutput{
        id: "123".to_string()
    };

    Json(output)
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Route::new()
    .at("/website/:website_id", get(get_website))
    .at("/website", post(create_website));
    Server::new(TcpListener::bind("127.0.0.1:3000")).run(app).await
}


// routing , methods, headers, cookies,