include .env
export

#### --- HELP --- ####
# This will output the help for each task
# thanks to https://marmelab.com/blog/2016/02/29/auto-documented-makefile.html
.PHONY: help
help: ## Display this help screen
	@awk 'BEGIN {FS = ":.*##"; printf "\nUsage:\n  make \033[36m<target>\033[0m\n"} /^[a-zA-Z_-]+:.*?##/ { printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2 } /^##@/ { printf "\n\033[1m%s\033[0m\n", substr($$0, 5) } ' $(MAKEFILE_LIST)

config_dir ?= ./configs

import_dir ?= $(config_dir)/import

.PHONY: curl2config
curl2config: ## Import curls from configs/import/ into configs/
	cargo run --bin curl2config -- --import-dir $(import_dir) --config-dir $(config_dir)

.PHONY: run
run: ## Interactive config menu (usage: make run config_dir=./configs)
	cargo run --bin pushtolimits -- --config-dir $(config_dir)

.PHONY: run_edit
run_edit: ## Interactive config menu (usage: make run_edit config_dir=./configs)
	cargo run --bin pushtolimits -- --edit

.PHONY: run_all
run_all: ## Run all configs without menu (usage: make run_all config_dir=./configs)
	cargo run --bin pushtolimits -- --all --config-dir $(config_dir)

.PHONY: compose_up
compose_up:
	docker compose -f ./compose/docker-compose.yml up -d

.PHONY: compose_down
compose_down:
	docker compose -f ./compose/docker-compose.yml down

.PHONY: compose_teardown
compose_teardown:
	docker compose -f ./compose/docker-compose.yml down -v
