# gga_abacus_wrapper

`gga_abacus_wrapper` is a small Rust CLI that bridges
[Gentleman Guardian Angel (GGA)](https://github.com/Gentleman-Programming/gentleman-guardian-angel)
with **Abacus RouteLLM** (OpenAI-compatible `chat/completions` API).

It is intended to be used by GGA as a provider “backend”: GGA generates the review prompt (rules +
diff/code) and this wrapper sends it to Abacus and returns the model output back to GGA.

## Context / Why this exists

GGA already provides the review workflow:

- selects what to review (staged files or diffs),
- loads review rules from `AGENTS.md`,
- builds a prompt,
- runs a configured provider,
- expects a deterministic response format (`STATUS: PASSED` / `STATUS: FAILED`) to allow or block
  a commit.

At the time of integration, GGA did **not** include a native Abacus provider.  
To keep GGA’s workflow intact while using Abacus RouteLLM for inference, we introduced:

- a local GGA provider case (`abacus`) in `lib/providers.sh`, and
- this wrapper binary (`gga_abacus_wrapper`) which performs the HTTP request to Abacus.

## Implementation notes

- Written in Rust (edition `2024`)
- Uses:
  - `reqwest` with `rustls-tls` + `json` (no OpenSSL dependency)
  - `tokio` runtime
  - `serde` / `serde_json` for typed JSON
- Uses `httpmock` for integration tests (no real API calls required during tests)

## Requirements

- Rust toolchain
- An Abacus RouteLLM API key

## Install

From the wrapper repository root (where `Cargo.toml` is):

```bash
cargo install --path .
```

This installs the binary to:

```
~/.cargo/bin/gga_abacus_wrapper (default)
or $CARGO_HOME/bin/gga_abacus_wrapper if CARGO_HOME is set
```

## Configuration

Required:

- `ABACUS_API_KEY` must be required.

Optional:

- `ABACUS_BASE_URL` — defaults to `https://routellm.abacus.ai/v1`
- `ABACUS_MODEL` — defaults to route-llm
- `ABACUS_TIMEOUT_SECS` — request timeout (e.g. 300)

Example:

```
export ABACUS_API_KEY="sk-..."
export ABACUS_BASE_URL="https://routellm.abacus.ai/v1"
export ABACUS_MODEL="route-llm"
export ABACUS_TIMEOUT_SECS="300"
```

## Usage

````bash
export ABACUS_API_KEY="..."
cat << 'EOF' | gga_abacus_wrapper
Rules:
- First line must be exactly: STATUS: PASSED or STATUS: FAILED

Code:
```rust
fn add(a: i32, b: i32) -> i32 { a + b }
EOF

### With GGA
In your `.gga` config:

````

---

## 📄 License

MIT

---
