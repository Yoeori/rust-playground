use clap::Parser;
use tower_http::cors::CorsLayer;

mod routes;

#[derive(Parser)]
#[command(about = "Hello-world api")]
struct Cli {
    #[arg(long, default_value = "0.0.0.0")]
    host: String,

    #[arg(long, default_value_t = 3000)]
    port: u16,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let app = routes::router().layer(CorsLayer::very_permissive());

    let addr = format!("{}:{}", cli.host, cli.port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();

    println!("Listening on http://{addr}");
    axum::serve(listener, app).await.unwrap();
}
