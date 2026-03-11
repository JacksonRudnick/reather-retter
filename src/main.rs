use dotenvy::dotenv;
use reqwest::get;
use tokio;
use serde_json;
use std::io;

//http://api.openweathermap.org/geo/1.0/direct?q={city name},{state code},{country code}&limit={limit}&appid={API key}
async fn get_coordinates(city: &str, state: &str, country: &str, api_key: &str) -> (f64, f64) {
    let url = format!("http://api.openweathermap.org/geo/1.0/direct?q={}, {}, {}&limit=1&appid={}", city, state, country, api_key);

    let response = get(url).await;
    match response {
        Ok(res) => {
            let body = res.text().await.unwrap();
            let json: serde_json::Value = serde_json::from_str(&body).unwrap();
            return (json[0]["lat"].as_f64().unwrap(), json[0]["lon"].as_f64().unwrap());
        },
        Err(err) => {
            println!("Error: {}", err);
            return (0.0, 0.0);
        }
    }
}

//http://api.openweathermap.org/data/2.5/weather?lat={lat}&lon={lon}&appid={API key}
async fn get_weather(lat: f64, lon: f64, api_key: &str) -> String {
    let url = format!("http://api.openweathermap.org/data/2.5/weather?lat={}&lon={}&appid={}", lat, lon, api_key);

    let response = get(url).await;
    match response {
        Ok(res) => {
            let body = res.text().await.unwrap();
            let json: serde_json::Value = serde_json::from_str(&body).unwrap();
            return json.to_string();
        },
        Err(err) => {
            println!("Error: {}", err);
            return "Error fetching weather".to_string();
        }
    }
}

#[tokio::main]
async fn main() {
    dotenv().unwrap();

    let api_key = std::env::var("OPENWEATHER_API_KEY").expect("Failed to grab api key!");

    let mut city = String::new();
    let mut state = String::new();
    let mut country = String::new();

    print!("Enter city name: ");
    io::stdin().read_line(&mut city).unwrap();

    print!("Enter state code: ");
    io::stdin().read_line(&mut state).unwrap();

    print!("Enter country code: ");
    io::stdin().read_line(&mut country).unwrap();

    let res = get_coordinates(&city, &state, &country, &api_key);

    println!("Fetching coordinates...");

    let (lat, lon) = res.await;
    
    println!("Coordinates: lat={}, lon={}", lat, lon);

    println!("Fetching weather data...");

    let weather = get_weather(lat, lon, &api_key).await;
    //println!("Weather: {}", weather);

    let weather: serde_json::Value = serde_json::from_str(&weather).unwrap();
    let wind_speed = weather["wind"]["speed"].as_f64().unwrap();
    let humidity = weather["main"]["humidity"].as_u64().unwrap();
    let feels_like = (weather["main"]["feels_like"].as_f64().unwrap() - 273.15) * 9.0 / 5.0 + 32.0; // Convert from Kelvin to Fahrenheit
    let temp = (weather["main"]["temp"].as_f64().unwrap() - 273.15) * 9.0 / 5.0 + 32.0; // Convert from Kelvin to Fahrenheit
    let temp_min = (weather["main"]["temp_min"].as_f64().unwrap() - 273.15) * 9.0 / 5.0 + 32.0; // Convert from Kelvin to Fahrenheit
    let temp_max = (weather["main"]["temp_max"].as_f64().unwrap() - 273.15) * 9.0 / 5.0 + 32.0; // Convert from Kelvin to Fahrenheit
    let sky = weather["weather"][0]["description"].as_str().unwrap();
    let wind_direction = match weather["wind"]["deg"].as_u64().unwrap() {
        d if d < 300 => "Northwest",
        d if d < 60 => "Northeast",
        d if d < 150 => "Southeast",
        d if d < 210 => "South",
        _ => "West",
    };

    let output = format!("Here are the weather statistics in {}, {}
        Feels like: {:.2}°F
        Current temp: {:.2}°F
        Min temp: {:.2}°F
        Max temp: {:.2}°F
        Humidity: {}%
        Sky: {}
        Wind speed: {} m/s
        Wind direction: {}", 
        city, state, feels_like,
        temp, temp_min, temp_max,
        humidity, sky, wind_speed,
        wind_direction
    );

    println!("{}", output);
}
