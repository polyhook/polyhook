# Contributing

## Setup

```bash
git clone https://github.com/polyhook/polyhook
cd polyhook

# Rust toolchain + wasm target
rustup target add wasm32-unknown-unknown

# Node (for TypeScript SDK) — uses pnpm, not npm
cd packages/sdk-ts && pnpm install && cd ../..

# Git hooks (formatting, spell check, README generation, and coverage checks on push)
make install-hooks
```

The committed pre-push hook runs `make format-check` before the existing checks
so contributors cannot push unformatted Rust, TypeScript, Go, Python, or .NET
sources after installing hooks. Unlike `make format`, the check is read-only: it
fails (without modifying files) when anything needs formatting.

Run the checks or fix formatting locally with:

```sh
make format-check   # verify formatting (fails if any source needs formatting)
make format         # rewrite sources in place to fix formatting
```

## Project Structure

```
core/                   Rust core — the only place logic lives
packages/sdk-rust/      Rust SDK
packages/sdk-ts/        TypeScript bindings
packages/sdk-go/        Go bindings
packages/sdk-dotnet/    C# bindings
packages/sdk-python/    Python bindings
```

## Building

```bash
# Build WASM artifact (required before building any language SDK)
make wasm

# Build all SDKs
cargo build                          # Rust (native)
cd packages/sdk-ts && pnpm build     # TypeScript
go build ./...                       # Go (from packages/sdk-go)
dotnet build packages/sdk-dotnet
```

## Running Tests

```bash
cargo test                          # Rust core + Rust SDK
cd packages/sdk-ts && pnpm test     # TypeScript SDK
cd packages/sdk-ts && pnpm lint     # TypeScript lint (warnings only for now)
go test ./...                       # Go SDK (from packages/sdk-go)
dotnet test packages/sdk-dotnet
```

## Adding Support for a New AI Tool

Hook documentation for each supported tool: [docs/tool-names.md](docs/tool-names.md)

All changes go in `core/src/`:

1. **`detect.rs`** — add detection heuristics (env vars, stdin shape) for the new tool
2. **`tools.rs`** — add vendor → canonical tool name mappings
3. **`events.rs`** — add vendor → canonical event name mappings
4. **`response.rs`** — add canonical `HookResponse` → vendor response serialization

Add the tool to `tools.toml`, then update the supported-tools tables in `README.md` and `FAQ.md` to match (run `make readme` to regenerate the per-SDK READMEs).

Rebuild WASM after any core change — all language SDKs pick it up automatically:

```bash
make wasm
```

## Adding a New Language Binding

1. Create `packages/sdk-<lang>/`
2. Load `polyhook.wasm` using your language's WASM runtime
3. Expose `read()` and `respond()` wrapping the WASM exports
4. Follow the host API in [BINDINGS.md](BINDINGS.md)
5. Add an entry to the SDK table in `ARCHITECTURE.md`

## Pull Requests

- One concern per PR
- Tests required for new tool support (add a fixture in `core/tests/fixtures/`)
- Update [`docs/tool-names.md`](docs/tool-names.md) for new tool name mappings
