# The commands used every day. Each target only runs what cargo and node already
# does; `make` alone lists them.

CARGO ?= cargo

.DEFAULT_GOAL := help
.PHONY: help build test lint fmt fmt-check check

help: ## List the targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "  make %-10s %s\n", $$1, $$2}'

build: ## Build shottie (target/debug/shottie)
	$(CARGO) build

test: ## Run every test
	$(CARGO) test
	cd adapters/playwright && { [ -d node_modules ] || npm ci; } && node --test

lint: ## Run clippy, warnings denied
	$(CARGO) clippy --all-targets

fmt: ## Format the code
	$(CARGO) fmt --all

fmt-check: ## Check the formatting, changing nothing
	$(CARGO) fmt --all --check

check: fmt-check lint test ## Every gate a piece must pass
