mod handlers;
mod models;

use actix_web::{middleware, App, HttpServer};
use log::info;
use std::io;

#[actix_web::main]
async fn main() -> io::Result<()> {
    // Initialize logger
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    // Load weather data at startup
    let weather_data = models::load_weather_data()
        .expect("Failed to load weather data");
    
    info!("Weather data loaded successfully");
    info!("Starting HTTP server at http://0.0.0.0:8000");

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            // Enable logger middleware
            .wrap(middleware::Logger::default())
            // Share weather data across all workers
            .app_data(actix_web::web::Data::new(weather_data.clone()))
            // Configure routes
            .configure(handlers::configure_routes)
    })
    .bind(("0.0.0.0", 8000))?
    .run()
    .await
}
