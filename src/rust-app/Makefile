# Weather API - Rust Implementation Makefile

.DEFAULT_GOAL := help

# Variables
BINARY_NAME := weather-api
CARGO := cargo

# Build the application in debug mode
build:
	@echo "Building Rust application..."
	$(CARGO) build

# Build the application in release mode
build-release:
	@echo "Building Rust application (release mode)..."
	$(CARGO) build --release

# Run the application
run:
	@echo "Running Rust application..."
	$(CARGO) run

# Run the application in release mode
run-release:
	@echo "Running Rust application (release mode)..."
	$(CARGO) run --release

# Run tests
test:
	@echo "Running tests..."
	$(CARGO) test

# Clean build artifacts
clean:
	@echo "Cleaning build artifacts..."
	$(CARGO) clean

# Check code without building
check:
	@echo "Checking code..."
	$(CARGO) check

# Format code
fmt:
	@echo "Formatting code..."
	$(CARGO) fmt

# Run clippy (linter)
clippy:
	@echo "Running clippy..."
	$(CARGO) clippy

# Help command
help:
	@echo "Weather API - Rust Implementation"
	@echo ""
	@echo "Available commands:"
	@echo "  make build         - Build the application (debug mode)"
	@echo "  make build-release - Build the application (release mode)"
	@echo "  make run           - Run the application (debug mode)"
	@echo "  make run-release   - Run the application (release mode)"
	@echo "  make test          - Run tests"
	@echo "  make clean         - Clean build artifacts"
	@echo "  make check         - Check code without building"
	@echo "  make fmt           - Format code"
	@echo "  make clippy        - Run clippy linter"
	@echo "  make help          - Show this help message"

.PHONY: build build-release run run-release test clean check fmt clippy help
