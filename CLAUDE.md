# Claude Code Configuration: jumprs

## Purpose
- Give Claude a durable mental model of the crate so completions stay aligned with real architecture.
- Capture the handful of patterns/principles that make patches feel native to this repo.

## 1. High-level map
- This is a single Rust library crate (edition 2024) that exposes a `Database` facade for multiple directory jumper formats (zoxide, z, autojump, fasd).
- `src/lib.rs` owns the public API and business logic (querying, ranking, mutation lifecycle).
- `src/backend/` hosts one file per backend plus `mod.rs` with the `Backend` enum and `JumpBackend` trait.
- `src/entry.rs` defines the frecency-scored `Entry` type, and `src/error.rs` defines the crate's `Error`/`Result`.

## 2. Key types & flows
- `Database` wraps a `Vec<Entry>`, the currently active `Backend`, and a `dirty` flag. Loading occurs through `Database::with_backend`, which dispatches to `Backend::detect` + `load_backend`.
- `Entry` is the single source of truth for rank/timestamp plus frecency math. Always instantiate it through `Entry::new` so timestamps stay in seconds. The frecency formula purposely mirrors z.sh; keep it untouched unless spec changes.
- `Backend` (enum) is the stable identifier that flows through public APIs, `Backend::detect`, and filesystem IO. It must remain in priority order: zoxide → z → autojump → fasd.
- `JumpBackend` trait standardizes IO: each backend must support `load`, `load_from`, `save`, `save_to`, `default_path`, and `serialize_entry`. Loading functions are responsible for filtering out directories that no longer exist; this keeps search results truthful.

## 3. Backend implementation patterns
- Stick to the per-backend file layout already used (e.g., `backend/z.rs`). Each backend implements `JumpBackend` plus helper fns like `parse_line`. Keep parsing tolerant but deterministic: return `Option<Entry>` for malformed rows and drop them silently.
- The choice between returning `Result` vs `Option` is deliberate: errors bubble when IO fails, but format hiccups only skip a line. Match that behavior.
- When writing files, follow existing helpers: `AutojumpBackend::save_to` and `ZoxideBackend::save_to` create parent dirs before writing because those databases live under `data_local_dir`. Do the same for any backend that writes outside `~`.
- All serializers should use `Entry::serialize_entry`-style format strings without trailing whitespace. Join with `\n` and let the caller flush once.

## 4. Mutation workflow
- Any mutating API (`add_visit`, `remove`, `clean`, `save`) must update `self.dirty`. Forgetting this breaks persistence. Tests and downstream tools rely on `Database::is_dirty` to decide when to flush.
- Always call `Database::save` (not `save_backend`) externally so the dirty flag resets. `save_backend` is intentionally `fn`-private.
- Auto-created databases (when files are missing) should start as empty vectors but keep a valid backend selection so later `save()` knows where to write.

## 5. Error handling conventions
- Use the crate-level `Error` enum for anything user-visible. Prefer `Error::DatabaseNotFound(PathBuf)` when a specific path is missing, and `Error::NoDatabaseFound` when detection exhausts options.
- Parsing errors should become `Error::ParseError` only if the entire load fails. For per-line issues, return `None` from the parser to skip quietly.
- Keep using `thiserror` derives; do not hand-roll `Display` impls.

## 6. Testing guidance
- Unit tests live beside the implementation in each module (see `entry.rs` and every backend). Follow that style: focused tests, no temp files unless IO behavior is under test (use `tempfile` from dev-dependencies).
- For backend parsing tests, cover both happy-path lines and malformed data. When touching IO, consider using `tempfile::NamedTempFile` and `JumpBackend::save_to`/`load_from`.
- Always run `cargo test` before handoff when logic changes. There are no custom scripts.

## 7. Adding or modifying backends
1. Add a module under `src/backend/` and export it from `backend/mod.rs`.
2. Implement the full `JumpBackend` trait, mirroring the IO + filter conventions. Document default file locations.
3. Update `Backend` enum + `detect` ordering + `Backend::default_path`.
4. Extend `Database::load_backend`/`save_backend` match arms and add targeted tests for parsing/serialization.

## 8. Coding style
- Follow Rust 2024 idioms: iterator chains, `collect::<Vec<_>>()`, `if let` for option matches. Avoid `unwrap()` outside of tests; use `?` and typed errors instead.
- Keep module-level docs (`//! ...`) current; they're rendered on docs.rs and double as onboarding for users.
- Use ASCII comments, short doc headers, and prefer descriptive names over abbreviations (`entries`, not `ents`).

## 9. Common gotchas
- Remember that multiple jumpers share the same `path|rank|timestamp` format but not storage locations—reuse helpers cautiously.
- Some backends (autojump) omit timestamps; we synthesize `now` so the frecency math keeps working. Maintain that pattern if schema lacks timestamps.
- `Backend::Auto` should never reach filesystem code paths; gate it early and map to a concrete backend first.

## 10. Tooling & commands
- Build/test with `cargo test`. There are no feature flags or binaries.
- Lints rely on `cargo clippy` defaults when available; run it if you touch larger surfaces, but tests are the only hard requirement.

Keep this file short but opinionated—edit it whenever architecture or conventions change so Claude stays in sync.
