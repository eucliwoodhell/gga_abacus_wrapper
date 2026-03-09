# Code Review Rules — gga_abacus_wrapper (Rust)

## Scope

This repo is a small CLI wrapper used by Git hooks. Reliability and deterministic output matter more than cleverness.

## ALL FILES

REJECT if:

- Output format can become ambiguous (must always include STATUS line when used as reviewer output).
- Any secret/key/token is logged or printed.
- Non-deterministic behavior without reason (randomness, time-based output).

REQUIRE:

- Errors must be actionable (include what failed and what env var to set).
- Any network call must have a timeout.
- All user-facing output intended for GGA must go to stdout; diagnostics go to stderr.

PREFER:

- Keep functions small and testable.
- Avoid unnecessary dependencies.

---

## Rust

REJECT if:

- `unwrap()` / `expect()` in production code (allowed in tests only).
- Ignoring `Result` with `let _ = ...` without justification.

ALLOW:

- `unwrap()` / `expect()` in test-only code:
- `tests/**`
- `src/**` inside `#[cfg(test)] mod tests { ... }`

REQUIRE:

- Use `Result<T, E>` and propagate errors cleanly.
- No panics for recoverable errors (network, env vars, JSON parsing).
- HTTP client must use TLS (rustls preferred).
- Parse JSON with typed structs OR handle schema errors explicitly.

PREFER:

- Separate pure logic into `lib.rs` for unit testing.
- Integration tests should mock HTTP (do not call real APIs by default).

---

## CLI Behavior Requirements

REQUIRE:

- Read full prompt from stdin.
- Environment variables:
  - `ABACUS_API_KEY` must be required.
  - `ABACUS_BASE_URL`, `ABACUS_MODEL`, `ABACUS_TIMEOUT_SECS` optional.
- On any failure, exit code must be non-zero and output must be:
  - First line: `STATUS: FAILED`
  - Then a short explanation.

---

## Response Format (MANDATORY)

Return exactly one of:
STATUS: PASSED
STATUS: FAILED

If FAILED, include at least one line in the format:
provider:error - <issue> - <details> - <suggested fix>
