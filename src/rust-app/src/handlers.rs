use actix_web::{get, web, HttpResponse, Responder};
use crate::models::WeatherData;
use serde_json::json;

/// Root endpoint - redirects to /docs (OpenAPI documentation)
/// Returns 302 redirect to match Python API behavior
#[get("/")]
async fn root() -> impl Responder {
    HttpResponse::Found()
        .append_header(("Location", "/docs"))
        .finish()
}

/// API Documentation endpoint
/// Returns information about the API and available endpoints
#[get("/docs")]
async fn docs() -> impl Responder {
    let api_info = json!({
        "title": "Weather API",
        "version": "0.1.0",
        "description": "A REST API for retrieving historical weather data",
        "endpoints": {
            "root": {
                "path": "/",
                "method": "GET",
                "description": "Redirects to /docs",
                "status": 302
            },
            "docs": {
                "path": "/docs",
                "method": "GET",
                "description": "API documentation and endpoint information",
                "status": 200
            },
            "countries": {
                "path": "/countries",
                "method": "GET",
                "description": "Get list of all available countries",
                "status": 200,
                "example_response": ["England", "France", "Germany", "Italy", "Peru", "Portugal", "Spain"]
            },
            "monthly_average": {
                "path": "/countries/{country}/{city}/{month}",
                "method": "GET",
                "description": "Get temperature data for a specific country, city, and month",
                "parameters": {
                    "country": "Country name (case-sensitive)",
                    "city": "City name (case-sensitive)",
                    "month": "Month name (case-sensitive)"
                },
                "status": 200,
                "example_request": "/countries/England/London/January",
                "example_response": {
                    "high": 45,
                    "low": 36
                }
            }
        },
        "available_countries": ["England", "France", "Germany", "Italy", "Peru", "Portugal", "Spain"],
        "available_months": [
            "January", "February", "March", "April", "May", "June",
            "July", "August", "September", "October", "November", "December"
        ]
    });
    
    HttpResponse::Ok().json(api_info)
}

/// OpenAPI JSON schema endpoint
/// Returns OpenAPI-compatible schema for API documentation tools
#[get("/openapi.json")]
async fn openapi() -> impl Responder {
    let openapi_schema = json!({
        "openapi": "3.0.0",
        "info": {
            "title": "Weather API",
            "description": "A REST API for retrieving historical weather data",
            "version": "0.1.0"
        },
        "paths": {
            "/": {
                "get": {
                    "summary": "Root endpoint",
                    "description": "Redirects to API documentation",
                    "responses": {
                        "302": {
                            "description": "Redirect to /docs"
                        }
                    }
                }
            },
            "/docs": {
                "get": {
                    "summary": "API Documentation",
                    "description": "Get API documentation and endpoint information",
                    "responses": {
                        "200": {
                            "description": "API documentation",
                            "content": {
                                "application/json": {}
                            }
                        }
                    }
                }
            },
            "/countries": {
                "get": {
                    "summary": "Get Countries",
                    "description": "Get list of all available countries",
                    "responses": {
                        "200": {
                            "description": "List of countries",
                            "content": {
                                "application/json": {
                                    "example": ["England", "France", "Germany", "Italy", "Peru", "Portugal", "Spain"]
                                }
                            }
                        }
                    }
                }
            },
            "/countries/{country}/{city}/{month}": {
                "get": {
                    "summary": "Get Monthly Average",
                    "description": "Get temperature data for a specific country, city, and month",
                    "parameters": [
                        {
                            "name": "country",
                            "in": "path",
                            "required": true,
                            "schema": {
                                "type": "string"
                            },
                            "description": "Country name (case-sensitive)"
                        },
                        {
                            "name": "city",
                            "in": "path",
                            "required": true,
                            "schema": {
                                "type": "string"
                            },
                            "description": "City name (case-sensitive)"
                        },
                        {
                            "name": "month",
                            "in": "path",
                            "required": true,
                            "schema": {
                                "type": "string"
                            },
                            "description": "Month name (case-sensitive)"
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Temperature data",
                            "content": {
                                "application/json": {
                                    "example": {
                                        "high": 45,
                                        "low": 36
                                    }
                                }
                            }
                        },
                        "500": {
                            "description": "Invalid country, city, or month"
                        }
                    }
                }
            }
        }
    });
    
    HttpResponse::Ok().json(openapi_schema)
}

/// Get list of all countries
#[get("/countries")]
async fn countries(data: web::Data<WeatherData>) -> impl Responder {
    let country_list: Vec<String> = data.keys().cloned().collect();
    HttpResponse::Ok().json(country_list)
}

/// Get monthly average temperature for a specific country, city, and month
#[get("/countries/{country}/{city}/{month}")]
async fn monthly_average(
    path: web::Path<(String, String, String)>,
    data: web::Data<WeatherData>,
) -> impl Responder {
    let (country, city, month) = path.into_inner();
    
    // Navigate through the nested HashMap structure
    match data.get(&country) {
        Some(country_data) => match country_data.get(&city) {
            Some(city_data) => match city_data.get(&month) {
                Some(temp_data) => HttpResponse::Ok().json(temp_data),
                None => HttpResponse::InternalServerError()
                    .body(format!("Month '{}' not found", month)),
            },
            None => HttpResponse::InternalServerError()
                .body(format!("City '{}' not found", city)),
        },
        None => HttpResponse::InternalServerError()
            .body(format!("Country '{}' not found", country)),
    }
}

/// Configure all application routes
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(root)
        .service(docs)
        .service(openapi)
        .service(countries)
        .service(monthly_average);
}
