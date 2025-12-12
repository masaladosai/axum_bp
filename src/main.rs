mod routes;

use axum::{Router, response::IntoResponse, routing::post};

use crate::routes::{index::homepage, login::{self, login}};

#[tokio::main]
async fn main() {
   let router_new = Router::new().route("/", post(homepage)).route("/login", post(login));

    let Listener=tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(Listener,router_new).await.unwrap();
    
   
}


