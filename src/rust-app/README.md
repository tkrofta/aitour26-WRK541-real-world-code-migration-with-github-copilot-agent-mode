# Weather API - Rust Implementation

A high-performance REST API for retrieving historical weather data, built with Rust using the actix-web framework and serde for JSON serialization.

## 📋 Prerequisites

- **Rust** (1.70 or later) - Install from [rustup.rs](https://rustup.rs/)
- **Cargo** (comes with Rust)

## 🚀 Quick Start

### Step 1: Navigate to the Rust project directory

```bash
cd src/rust-app
```

### Step 2: Build the project

```bash
make build
# or
cargo build
```

### Step 3: Run the application

```bash
make run
# or
cargo run
```

The server will start on `http://0.0.0.0:8000`

## 🛠️ Development Commands

### Build Commands

```bash
# Debug build (faster compilation, slower runtime)
make build
cargo build

# Release build (optimized for performance)
make build-release
cargo build --release
```

### Run Commands

```bash
# Run in debug mode
make run
cargo run

# Run in release mode (recommended for production)
make run-release
cargo run --release
```

### Testing

```bash
make test
cargo test
```

### Code Quality

```bash
# Format code
make fmt
cargo fmt

# Run linter
make clippy
cargo clippy

# Check code without building
make check
cargo check
```

### Clean Build Artifacts

```bash
make clean
cargo clean
```

## 📡 API Endpoints

### Root Endpoint
**GET /** - Redirects to API documentation
- Returns: `302 Found` with redirect to `/docs`

### Get Countries
**GET /countries** - Get list of all available countries
- Returns: JSON array of country names
- Example: `["England", "France", "Germany", "Italy", "Peru", "Portugal", "Spain"]`

### Get Monthly Average
**GET /countries/{country}/{city}/{month}** - Get temperature data for a specific location and month
- Parameters:
  - `country`: Country name (case-sensitive)
  - `city`: City name (case-sensitive)
  - `month`: Month name (case-sensitive)
- Returns: JSON object with temperature data
- Example: `/countries/England/London/January`
  ```json
  {
    "high": 45,
    "low": 36
  }
  ```

## 🏗️ Project Structure

```
rust-app/
├── Cargo.toml          # Project dependencies and configuration
├── Makefile            # Build and run commands
├── README.md           # This file
├── data/
│   └── weather.json    # Historical weather data
└── src/
    ├── main.rs         # Application entry point and server setup
    ├── models.rs       # Data structures and JSON loading
    └── handlers.rs     # API route handlers
```

## 🔧 Configuration

The application uses the following configuration:
- **Host**: `0.0.0.0` (all interfaces)
- **Port**: `8000`
- **Data File**: `data/weather.json`

To modify these, edit the `src/main.rs` file.

## 📊 Performance

Rust provides significant performance benefits over Python:
- **Memory Safety**: No garbage collection overhead
- **Zero-cost Abstractions**: Compile-time optimizations
- **Async Runtime**: Efficient async I/O with actix-web
- **Fast Startup**: Near-instant server startup time

## 🧪 Testing the API

### Using curl

```bash
# Test root endpoint
curl -I http://localhost:8000/

# Get countries
curl http://localhost:8000/countries

# Get specific weather data
curl http://localhost:8000/countries/England/London/January
curl http://localhost:8000/countries/Spain/Seville/July
```

### Run existing test suite

The shell tests from the Python version can be used:

```bash
# Start the Rust server
make run

# In another terminal, run the tests
cd ../
bash ./tests/test_endpoints.sh
```

## 🔄 Migration from Python

This Rust implementation maintains 100% API compatibility with the Python FastAPI version:
- Same endpoints
- Same URL structure
- Same response formats
- Same HTTP status codes

### Key Differences:
- **Performance**: Significantly faster request handling
- **Memory**: Lower memory footprint
- **Deployment**: Single binary, no Python runtime needed
- **Type Safety**: Compile-time type checking
- **Error Handling**: More robust error handling at compile time

## 📝 Dependencies

- **actix-web** (4.9): Web framework
- **actix-rt** (2.10): Async runtime
- **serde** (1.0): Serialization framework
- **serde_json** (1.0): JSON support
- **tokio** (1.0): Async runtime utilities
- **env_logger** (0.11): Logging
- **log** (0.4): Logging facade
- **anyhow** (1.0): Error handling
- **thiserror** (1.0): Error types

## 🐛 Troubleshooting

### Port already in use
```bash
# Kill existing processes on port 8000
pkill -f weather-api
# or
lsof -ti:8000 | xargs kill
```

### Data file not found
Ensure `data/weather.json` exists in the rust-app directory:
```bash
ls -l data/weather.json
```

### Build errors
Update Rust to the latest version:
```bash
rustup update
```

## 📚 Additional Resources

- [Actix-web Documentation](https://actix.rs/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Serde Documentation](https://serde.rs/)
- [Cargo Book](https://doc.rust-lang.org/cargo/)

## 📄 License

See the main project LICENSE file.
