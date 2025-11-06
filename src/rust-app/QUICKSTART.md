# 🚀 Quick Start - Rust Weather API

## 📋 Prerequisites
- Rust 1.70+ installed ([Install here](https://rustup.rs/))

## ⚡ Get Started in 3 Steps

### 1️⃣ Navigate to Rust project
```bash
cd src/rust-app
```

### 2️⃣ Build the project
```bash
make build
# OR
cargo build
```
*First build takes 2-5 minutes*

### 3️⃣ Run the server
```bash
make run
# OR
cargo run
```

**Server starts at**: `http://0.0.0.0:8000`

---

## 🧪 Test It Works

```bash
# Get countries
curl http://localhost:8000/countries

# Get weather data
curl http://localhost:8000/countries/England/London/January
```

---

## 📚 Full Documentation

- **Detailed Setup**: See [GETTING_STARTED.md](./GETTING_STARTED.md)
- **API Reference**: See [README.md](./README.md)

---

## 🛑 Stop Server

Press `Ctrl + C` in the terminal running the server.

---

**That's it! 🎉 Your Rust Weather API is running!**
