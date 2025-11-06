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

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, App};
    use crate::models;

    /// Expected number of countries in the weather data
    const EXPECTED_COUNTRIES_COUNT: usize = 7;

    /// Helper function to create test app with weather data
    fn create_test_app() -> App<
        impl actix_web::dev::ServiceFactory<
            actix_web::dev::ServiceRequest,
            Config = (),
            Response = actix_web::dev::ServiceResponse,
            Error = actix_web::Error,
            InitError = (),
        >,
    > {
        let weather_data = models::load_weather_data().expect("Failed to load test data");

        App::new()
            .app_data(web::Data::new(weather_data))
            .configure(configure_routes)
    }

    #[actix_web::test]
    async fn test_root_redirect() {
        let app = test::init_service(create_test_app()).await;
        let req = test::TestRequest::get().uri("/").to_request();
        let resp = test::call_service(&app, req).await;
        
        // Check status is 302 (Found/Redirect)
        assert_eq!(resp.status(), 302);
        
        // Check Location header points to /docs
        let location = resp.headers().get("Location").unwrap();
        assert_eq!(location.to_str().unwrap(), "/docs");
    }

    #[actix_web::test]
    async fn test_docs_endpoint() {
        let app = test::init_service(create_test_app()).await;
        let req = test::TestRequest::get().uri("/docs").to_request();
        let resp = test::call_service(&app, req).await;
        
        assert!(resp.status().is_success());
        
        let body = test::read_body(resp).await;
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        
        assert_eq!(json["title"], "Weather API");
        assert_eq!(json["version"], "0.1.0");
    }

    #[actix_web::test]
    async fn test_openapi_endpoint() {
        let app = test::init_service(create_test_app()).await;
        let req = test::TestRequest::get().uri("/openapi.json").to_request();
        let resp = test::call_service(&app, req).await;
        
        assert!(resp.status().is_success());
        
        let body = test::read_body(resp).await;
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        
        assert_eq!(json["openapi"], "3.0.0");
        assert!(json["paths"].is_object());
    }

    #[actix_web::test]
    async fn test_countries_endpoint() {
        let app = test::init_service(create_test_app()).await;
        let req = test::TestRequest::get().uri("/countries").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), 200);

        let body = test::read_body(resp).await;
        let country_list: Vec<String> = serde_json::from_slice(&body).unwrap();

        // Check that we have all expected countries
        assert_eq!(country_list.len(), EXPECTED_COUNTRIES_COUNT);
        assert!(country_list.contains(&"England".to_string()));
        assert!(country_list.contains(&"France".to_string()));
        assert!(country_list.contains(&"Germany".to_string()));
        assert!(country_list.contains(&"Italy".to_string()));
        assert!(country_list.contains(&"Peru".to_string()));
        assert!(country_list.contains(&"Portugal".to_string()));
        assert!(country_list.contains(&"Spain".to_string()));
    }

    #[actix_web::test]
    async fn test_monthly_average_england_london() {
        let app = test::init_service(create_test_app()).await;
        let req = test::TestRequest::get()
            .uri("/countries/England/London/January")
            .to_request();
        let resp = test::call_service(&app, req).await;
        
        assert_eq!(resp.status(), 200);
        
        let body = test::read_body(resp).await;
        let data: serde_json::Value = serde_json::from_slice(&body).unwrap();
        
        assert_eq!(data["high"], 45);
        assert_eq!(data["low"], 36);
    }

    #[actix_web::test]
    async fn test_monthly_average_different_cities() {
        let app = test::init_service(create_test_app()).await;
        
        // Test France/Paris
        let req = test::TestRequest::get()
            .uri("/countries/France/Paris/June")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        
        let body = test::read_body(resp).await;
        let data: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(data["high"].is_number());
        assert!(data["low"].is_number());
    }

    #[actix_web::test]
    async fn test_all_months_available() {
        let app = test::init_service(create_test_app()).await;
        let months = [
            "January", "February", "March", "April", "May", "June",
            "July", "August", "September", "October", "November", "December"
        ];
        
        for month in months {
            let uri = format!("/countries/England/London/{}", month);
            let req = test::TestRequest::get().uri(&uri).to_request();
            let resp = test::call_service(&app, req).await;
            
            assert_eq!(resp.status(), 200, "Month {} should be available", month);
            
            let body = test::read_body(resp).await;
            let data: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert!(data["high"].is_number());
            assert!(data["low"].is_number());
        }
    }

    #[actix_web::test]
    async fn test_all_countries_and_cities() {
        let app = test::init_service(create_test_app()).await;
        let test_cases = vec![
            ("England", "London"),
            ("France", "Paris"),
            ("Germany", "Berlin"),
            ("Peru", "Lima"),
            ("Portugal", "Lisbon"),
            ("Portugal", "Porto"),
            ("Italy", "Montepulciano"),
            ("Spain", "Seville"),
        ];
        
        for (country, city) in test_cases {
            let uri = format!("/countries/{}/{}/January", country, city);
            let req = test::TestRequest::get().uri(&uri).to_request();
            let resp = test::call_service(&app, req).await;
            
            assert_eq!(resp.status(), 200, "{}/{} should be accessible", country, city);
            
            let body = test::read_body(resp).await;
            let data: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert!(data.is_object());
            assert!(data["high"].is_number());
            assert!(data["low"].is_number());
        }
    }

    #[actix_web::test]
    async fn test_invalid_country() {
        let app = test::init_service(create_test_app()).await;
        let req = test::TestRequest::get()
            .uri("/countries/NonExistentCountry/SomeCity/January")
            .to_request();
        let resp = test::call_service(&app, req).await;

        // Should return 500 Internal Server Error for invalid data
        assert_eq!(resp.status(), 500);
    }

    #[actix_web::test]
    async fn test_invalid_city() {
        let app = test::init_service(create_test_app()).await;
        let req = test::TestRequest::get()
            .uri("/countries/England/NonExistentCity/January")
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), 500);
    }

    #[actix_web::test]
    async fn test_invalid_month() {
        let app = test::init_service(create_test_app()).await;
        let req = test::TestRequest::get()
            .uri("/countries/England/London/NonExistentMonth")
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), 500);
    }

    #[actix_web::test]
    async fn test_case_sensitivity() {
        let app = test::init_service(create_test_app()).await;

        // lowercase should fail
        let req = test::TestRequest::get()
            .uri("/countries/england/london/january")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 500);

        // uppercase should fail
        let req = test::TestRequest::get()
            .uri("/countries/ENGLAND/LONDON/JANUARY")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 500);
    }
}
