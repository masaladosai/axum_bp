use axum::response::IntoResponse;

pub async fn homepage()->impl IntoResponse{
    println!("homepage triggered");
    "homepage"
}