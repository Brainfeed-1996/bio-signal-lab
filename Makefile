.PHONY: help up down build test lint fmt clean dev-backend dev-frontend db-migrate db-seed generate-data

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'

up: ## Start all services with docker compose
	docker compose -f docker/docker-compose.yml up -d --build
	@echo "Services started: frontend http://localhost:3000, API http://localhost:8080"

down: ## Stop all services
	docker compose -f docker/docker-compose.yml down

build: ## Build Rust workspace
	cargo build --release

test: ## Run all tests
	cargo test --workspace
	cd frontend && npm run typecheck

lint: ## Run linters
	cargo clippy --workspace -- -D warnings
	cd frontend && npm run lint

fmt: ## Format code
	cargo fmt --all
	cd frontend && npx prettier --write src/

clean: ## Clean build artifacts
	cargo clean
	rm -rf frontend/node_modules frontend/dist
	docker compose -f docker/docker-compose.yml down -v

dev-backend: ## Run backend in dev mode
	cargo run -p api-server -- --port 8080

dev-frontend: ## Run frontend in dev mode
	cd frontend && npm run dev

db-migrate: ## Run database migrations
	docker compose -f docker/docker-compose.yml exec postgres psql -U postgres -d bio_signals -f /docker-entrypoint-initdb.d/01-init.sql

db-seed: ## Seed database with sample data
	cd python && python scripts/generate_sample_data.py

generate-data: ## Generate sample data files
	cd scripts && python generate_sample_data.py
