![](assets/images/banner.jpg)

# Combobulate

Combobulate is a governance and configuration management tool for development environments. It provides bootstrapping and synchronization against official upstreams as well as other public and private repositories under several different trust levels. Adopted configurations can be divested as well as adopted, and full constraints, requirements, and conflicts are supported between concepts.

## Installation

Install from source:

```bash
cargo install --path crates/combobulate-cli
```

## Quick Start

```bash
# Check configuration drift against upstreams
combobulate check

# Sync configuration from upstreams
combobulate sync

# Validate configuration consistency
combobulate validate

# Bootstrap a new project from a manifest
combobulate bootstrap
```

## Development

Requires Rust (stable) and [uv](https://docs.astral.sh/uv/) for Python tooling.

```bash
# Clone and build
git clone https://github.com/shift-leftists/combobulate.git
cd combobulate
cargo build --workspace

# Run checks
cargo clippy --workspace -- -D warnings
cargo fmt --check
cargo test --workspace

# Python environment (optional, for bindings/pre-commit hooks)
uv sync
uv run pytest
uv run ruff check .
uv run ty check .
```

## Running

```bash
# Show available commands
cargo run -- --help

# Run a subcommand
cargo run -- sync
cargo run -- check
cargo run -- validate
cargo run -- bootstrap
```

Once installed (via `cargo install --path crates/combobulate-cli`), the binary is available as `combobulate`:

```bash
combobulate check
combobulate sync
```

## License

MIT
