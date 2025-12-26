# Build helpers for gopen

build:
	cargo build

release:
	cargo build --release

install:
	cargo install --path . --locked
