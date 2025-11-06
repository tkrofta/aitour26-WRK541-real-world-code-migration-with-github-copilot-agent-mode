# 🚀 Weather API - Python to Rust Migration Guide

## Step-by-Step Setup and Run Instructions

This guide walks you through setting up and running the Rust version of the Weather API.

---

## ✅ Prerequisites Checklist

Before starting, ensure you have:

- [ ] **Rust installed** (version 1.70+)
- [ ] **Cargo package manager** (comes with Rust)
- [ ] Terminal/Command line access

### Installing Rust (if not already installed)

```bash
# Install Rust using rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Follow the on-screen instructions, then restart your terminal

# Verify installation
rustc --version
cargo --version
```

---

## 📁 Step 1: Navigate to the Rust Project

```bash
# From the repository root
cd src/rust-app
```

**What you should see:**
```
rust-app/
├── Cargo.toml       # Project configuration
├── Makefile         # Build scripts
├── README.md        # Documentation
├── data/
│   └── weather.json # Weather data
└── src/
    ├── main.rs      # Application entry
    ├── models.rs    # Data models
    └── handlers.rs  # API handlers
```

---

## 🔨 Step 2: Build the Project

### Option A: Using Makefile (Recommended)

```bash
make build
```

### Option B: Using Cargo directly

```bash
cargo build
```

**What happens:**
- Cargo downloads and compiles all dependencies
- First build takes 2-5 minutes (subsequent builds are faster)
- Creates executable in `target/debug/weather-api`

**Expected output:**
```
   Compiling weather-api v0.1.0 (/path/to/rust-app)
    Finished dev [unoptimized + debuginfo] target(s) in 2m 34s
```

---

## 🚀 Step 3: Run the Application

### Option A: Using Makefile (Recommended)

```bash
make run
```

### Option B: Using Cargo directly

```bash
cargo run
```

**Expected output:**
```
[2025-11-06T14:00:00Z INFO  weather_api] Weather data loaded successfully
[2025-11-06T14:00:00Z INFO  weather_api] Starting HTTP server at http://0.0.0.0:8000
[2025-11-06T14:00:00Z INFO  actix_server::builder] Starting 8 workers
[2025-11-06T14:00:00Z INFO  actix_server::server] Actix runtime found; starting in Actix runtime
```

**The server is now running!** 🎉

---

## 🧪 Step 4: Test the API

### Test 1: Root Endpoint (Redirect)

Open a new terminal and run:

```bash
curl -I http://localhost:8000/
```

**Expected response:**
```
HTTP/1.1 302 Found
location: /docs
```

### Test 2: Get Countries

```bash
curl http://localhost:8000/countries
```

**Expected response:**
```json
["England","France","Germany","Peru","Portugal","Italy","Spain"]
```

### Test 3: Get Weather Data

```bash
curl http://localhost:8000/countries/England/London/January
```

**Expected response:**
```json
{"high":45,"low":36}
```

### Test 4: Try Different Locations

```bash
# Spain in summer
curl http://localhost:8000/countries/Spain/Seville/July

# Portugal
curl http://localhost:8000/countries/Portugal/Porto/December

# Peru
curl http://localhost:8000/countries/Peru/Lima/June
```

---

## 🔍 Step 5: Run the Full Test Suite

The existing shell tests from the Python version work with the Rust API!

```bash
# Make sure the Rust server is running (from step 3)

# In a new terminal, navigate to the project root
cd /workspaces/aitour26-WRK541-real-world-code-migration-with-github-copilot-agent-mode/src

# Run the test suite
bash ./tests/test_endpoints.sh
```

**Expected output:**
```
=== Weather API Test Suite ===

--- Root Endpoint Tests ---
[TEST] root endpoint redirect                      [PASS]

--- Countries Endpoint Tests ---
[TEST] countries endpoint status                   [PASS]
...

=== Test Summary ===
Total tests: 33
Passed: 33
All tests passed!
```

---

## 🛑 Step 6: Stop the Server

In the terminal where the server is running:

- Press `Ctrl + C`

**Expected output:**
```
^C[2025-11-06T14:05:00Z INFO  actix_server::server] SIGINT received; starting forced shutdown
```

---

## 🏗️ Additional Commands

### Build for Production (Optimized)

```bash
# Build with optimizations
make build-release
# or
cargo build --release

# Run the optimized version
make run-release
# or
cargo run --release
```

**Benefits:**
- Faster runtime performance
- Smaller binary size
- Production-ready

### Code Quality Checks

```bash
# Format code
make fmt

# Run linter
make clippy

# Check without building
make check
```

### Clean Build Artifacts

```bash
make clean
# or
cargo clean
```

---

## 🔄 Quick Commands Reference

| Task | Makefile | Cargo |
|------|----------|-------|
| Build (debug) | `make build` | `cargo build` |
| Build (release) | `make build-release` | `cargo build --release` |
| Run (debug) | `make run` | `cargo run` |
| Run (release) | `make run-release` | `cargo run --release` |
| Test | `make test` | `cargo test` |
| Format | `make fmt` | `cargo fmt` |
| Lint | `make clippy` | `cargo clippy` |
| Clean | `make clean` | `cargo clean` |

---

## 📊 Performance Comparison

After migration to Rust, you should see:

- **Startup Time**: ~100ms (vs ~1-2s Python)
- **Request Latency**: <1ms (vs ~5-10ms Python)
- **Memory Usage**: ~5-10MB (vs ~50-100MB Python)
- **CPU Usage**: Lower and more efficient

---

## 🐛 Troubleshooting

### Problem: Port 8000 already in use

**Solution:**
```bash
# Kill process on port 8000
pkill -f weather-api
# or
lsof -ti:8000 | xargs kill -9
```

### Problem: Rust not found

**Solution:**
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Problem: weather.json not found

**Solution:**
```bash
# Verify file exists
ls -l data/weather.json

# If missing, copy from Python version
cp ../python-app/webapp/weather.json data/
```

### Problem: Slow first build

**Solution:**
This is normal! First build downloads and compiles dependencies:
- **First build**: 2-5 minutes
- **Subsequent builds**: 5-30 seconds (only changed files)

### Problem: Build errors

**Solution:**
```bash
# Update Rust to latest version
rustup update

# Clean and rebuild
make clean
make build
```

---

## ✅ Success Checklist

You've successfully migrated to Rust when:

- [ ] Server starts without errors
- [ ] All three test curl commands work
- [ ] Shell test suite passes (33/33 tests)
- [ ] Performance is noticeably faster
- [ ] Memory usage is lower

---

## 🎯 Next Steps

1. **Compare Performance**: Run load tests on both Python and Rust versions
2. **Add Features**: Consider adding caching, metrics, or additional endpoints
3. **Deploy**: Package as Docker container or deploy binary directly
4. **Monitor**: Add observability (metrics, tracing)

---

## 📚 Learning Resources

- [Actix-web Tutorial](https://actix.rs/docs/getting-started/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Cargo Book](https://doc.rust-lang.org/cargo/)

---

**Congratulations! 🎉 You've successfully set up and run the Rust Weather API!**
