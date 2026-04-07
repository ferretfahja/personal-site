use axum::{routing::get, Router, response::Html};
use tera::{Tera, Context};
use std::sync::Arc;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let tera = Tera::new("templates/**/*").unwrap();
    let tera = Arc::new(tera);

    let app = Router::new()
        .route("/", get(home))
        .route("/about", get(about))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(tera);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn home(
    axum::extract::State(tera): axum::extract::State<Arc<Tera>>,
) -> Html<String> {
    let mut ctx = Context::new();
    ctx.insert("title", "Nate's Personal Site");
    ctx.insert("bio", "Fullstack dev, Rustacean in training, ferret enthusiast.");

    let rendered = tera.render("home.html", &ctx).unwrap();
    Html(rendered)
}

async fn about(
    axum::extract::State(tera): axum::extract::State<Arc<Tera>>,
) -> Html<String> {
    let mut ctx = Context::new();
    ctx.insert("title", "Nate's Personal Site");
    ctx.insert("bio", "Fullstack dev, Rustacean in training, ferret enthusiast.");

    let rendered = tera.render("about.html", &ctx).unwrap();
    Html(rendered)
}