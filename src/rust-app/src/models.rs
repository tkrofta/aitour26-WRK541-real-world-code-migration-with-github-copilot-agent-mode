use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

/// Temperature data with high and low values
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TemperatureData {
    pub high: i32,
    pub low: i32,
}

/// City data containing temperature data for each month
pub type CityData = HashMap<String, TemperatureData>;

/// Country data containing cities
pub type CountryData = HashMap<String, CityData>;

/// Complete weather data structure
pub type WeatherData = HashMap<String, CountryData>;

/// Load weather data from JSON file
pub fn load_weather_data() -> Result<WeatherData, Box<dyn std::error::Error>> {
    let data_path = "data/weather.json";
    let contents = fs::read_to_string(data_path)
        .map_err(|e| format!("Failed to read {}: {}", data_path, e))?;
    
    let weather_data: WeatherData = serde_json::from_str(&contents)
        .map_err(|e| format!("Failed to parse weather data: {}", e))?;
    
    Ok(weather_data)
}
