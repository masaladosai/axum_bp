use axum::response::IntoResponse;

pub async fn login() -> impl IntoResponse {
    println!("login route triggered");
    "login route response"
    
}