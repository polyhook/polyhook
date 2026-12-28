# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- **Breaking (Rust):** `read`, `read_from`, `respond`, `respond_to` and
  `parse_event` return the new typed `polyhook::Error` instead of a `String`.
  `?` still works in a function that returns `Result<_, String>`. A direct
  return needs `?` or `map_err` ([#156]).
- The parse error text in the Rust and Python SDKs now says what to check
  ([#156]).

### Fixed

- Rust `respond` and `respond_to` flush the response, so a full stdout or a
  broken pipe returns an error. Before, a block could be lost with exit code 0
  ([#156]).
- The WASM layer escapes the error text, so a cause with a quote no longer
  gives the SDKs broken JSON.
- Cline tool hooks no longer fail open. The real `PreToolUse`/`PostToolUse`
  payloads (and the Cline CLI's `tool_call`/`tool_result`) now give the event,
  tool, input, output and session id, and replies carry the `cancel`,
  `errorMessage` and `overrideInput` fields that Cline reads ([#160]).

### Added

- Declared a minimum supported Rust version of 1.88 on `polyhook` and
  `polyhook-core`, verified by a new CI job.

## [0.2.1] - 2026-11-24

### Changed

- **Breaking:** Claude Code (and Codex, Pi) `Stop` now normalizes to the new
  `turn:stop` event instead of `session:stop`. `Stop` fires each time the
  agent finishes a reply; only `SessionEnd` maps to `session:stop` now.
  Gemini CLI `AfterAgent` (once per turn) moves from `agent:stop` to
  `turn:stop`. Hooks that listened on `session:stop` or `agent:stop` for
  per-turn stops must listen on `turn:stop` ([#82]).

### Added

- `turn:stop` event with a `reply` field: the agent's final reply text.
  Filled from Claude Code/Codex/Pi `last_assistant_message`, Gemini CLI
  `prompt_response` and Hermes `assistant_response`. When a Claude
  Code-format payload has no `last_assistant_message`, the native Rust SDK
  reads the last assistant text from the transcript; WASM SDKs cannot read
  files and leave `reply` null.
- Hermes `post_llm_call` maps to `turn:stop`.
- `transcriptPath` field: the caller's `transcript_path`, on every event that
  carries it ([#82]).

### Fixed

- Claude Code lifecycle hooks (`Stop`, `SubagentStop`, `UserPromptSubmit`,
  `PreCompact`, `PermissionRequest`) are now detected as `claude-code`
  instead of `unknown`, and `SessionStart`/`SessionEnd` normalize to
  `session:start`/`session:stop`. Claude Code `SessionStart`/`SessionEnd`
  hooks are told apart from Gemini CLI by `CLAUDE_PROJECT_DIR` (Gemini CLI
  sets it too, but also sets `GEMINI_PROJECT_DIR`), so approving them no
  longer emits Gemini's `{"decision":"allow"}`, which Claude Code rejects.
  Codex payloads (`turn_id`) still win over the shared event names ([#63]).

### Security

- Removed the unmaintained `wee_alloc` crate (GitHub security advisory
  "wee_alloc is Unmaintained"). The WASM build now uses the Rust standard allocator. `polyhook.wasm` grows
  by about 5 KB.

## [0.2.0] - 2026-09-26

### Added

- `prompt:submit` event with a `prompt` field, and a `ContextResponse`
  (`{ action: "context", context }`) that adds text to the model's context
  for the turn. Supported on Claude Code, Pi, Gemini CLI (`BeforeAgent`),
  Hermes (`pre_llm_call`) and Cline (`UserPromptSubmit`); Cursor, Windsurf and
  Amp receive it as approve ([#73]).
- Codex caller, detected by its per-turn `turn_id` or `POLYHOOK_CALLER=codex`,
  using Claude Code-compatible payloads and responses ([#74]).

### Changed

- **Breaking:** Hermes `pre_llm_call` now normalizes to `prompt:submit`
  instead of `notification` ([#73]).
- **Breaking (Rust):** `CallerKind`, `HookEventEvent` and `HookResponse` gained
  variants, so exhaustive `match`es need new arms ([#73], [#74]).
- Split `core/src/parse.rs` helpers into `core/src/parse/` submodules; no
  behavior change ([#75]).
- Refreshed the embedded `polyhook.wasm` artifact bundled with the Go SDK.

## [0.1.11] - 2026-06-19

### Fixed

- Moved `schema.json` into the core crate so it is included in the published
  package and crates.io publishing no longer fails ([#38]).

## [0.1.10] - 2026-06-18

### Fixed

- Pointed the TypeScript SDK `repository` URL at `polyhook/polyhook` so npm
  provenance/publishing works correctly ([#37]).

## [0.1.9] - 2026-06-18

### Fixed

- Reverted the TypeScript SDK package rename to restore the previous package
  name and unblock npm publishing ([#36]).

## [0.1.8] - 2026-06-18

### Fixed

- Infer `tool:before` / `tool:after` events when the vendor event field is
  missing from the hook envelope ([#34]).

## [0.1.7] - 2026-06-15

### Added

- Hermes Agent hook support.

### Changed

- Renamed the TypeScript SDK package to `polyhook` ([#21]).
- Regenerated SDK outputs via the `make` targets and preserved the generated
  TypeScript `HookResponse` type.

## [0.1.6] - 2026-06-10

### Added

- GitHub Pages landing page.
- `FAQ.md` documentation.

### Fixed

- Pointed `build.rs` at the workspace-root `schema.json` to eliminate the
  duplicate schema file ([#16]).

## [0.1.5] - 2026-06-05

### Added

- Gemini CLI hook support ([#10]).
- Project logo asset.

### Fixed

- Use `hookSpecificOutput` deny for Claude Code `PreToolUse` blocks ([#12]).
- Corrected logo alignment in the README.

### Changed

- Colocated Rust tests into `_tests.rs` files and enabled `clippy::all` plus
  warnings-as-errors workspace-wide.

## [0.1.4] - 2026-06-02

### Fixed

- Detect `hook_event_name` from the real Claude Code runtime ([#6]).

## [0.1.3] - 2026-06-02

### Changed

- Migrated the TypeScript SDK build to Vite with dual ESM + CJS output ([#4]),
  and updated the README accordingly.

## [0.1.0] - 2026-06-02

Initial documented history. This entry rolls up the initial public release and
the early publishing/CI hardening that followed across v0.1.0, v0.1.1 and
v0.1.2.

### Added

- Initial release of Polyhook: a Rust core library with SDKs for TypeScript,
  Go, Python and .NET, plus the JSON schema for hook type definitions, the
  workspace `Cargo.toml`, Makefile, and per-package READMEs.
- GitHub Actions CI workflows with coverage enforcement across all SDKs.
- MIT license, cspell spell checking, and a pre-push git hook.

### Fixed

- Registry publishing reliability: OIDC trusted publishing for npm, retry and
  backoff for crates.io indexing races, embedded and refreshed `polyhook.wasm`
  for the Go SDK, and assorted module-path and metadata corrections.

[Unreleased]: https://github.com/polyhook/polyhook/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/polyhook/polyhook/compare/v0.2.0...v0.2.1
[0.1.11]: https://github.com/polyhook/polyhook/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/polyhook/polyhook/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/polyhook/polyhook/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/polyhook/polyhook/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/polyhook/polyhook/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/polyhook/polyhook/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/polyhook/polyhook/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/polyhook/polyhook/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/polyhook/polyhook/compare/v0.1.2...v0.1.3
[0.1.0]: https://github.com/polyhook/polyhook/releases/tag/v0.1.0
[#4]: https://github.com/polyhook/polyhook/pull/4
[#6]: https://github.com/polyhook/polyhook/pull/6
[#10]: https://github.com/polyhook/polyhook/pull/10
[#12]: https://github.com/polyhook/polyhook/pull/12
[#16]: https://github.com/polyhook/polyhook/pull/16
[#21]: https://github.com/polyhook/polyhook/pull/21
[#34]: https://github.com/polyhook/polyhook/pull/34
[#36]: https://github.com/polyhook/polyhook/pull/36
[#37]: https://github.com/polyhook/polyhook/pull/37
[#38]: https://github.com/polyhook/polyhook/pull/38
[#63]: https://github.com/polyhook/polyhook/issues/63
[#73]: https://github.com/polyhook/polyhook/pull/73
[#74]: https://github.com/polyhook/polyhook/pull/74
[#75]: https://github.com/polyhook/polyhook/pull/75
[#82]: https://github.com/polyhook/polyhook/pull/82
[#156]: https://github.com/polyhook/polyhook/issues/156
[#160]: https://github.com/polyhook/polyhook/issues/160
