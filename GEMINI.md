---
description: "Project operating charter for Occipital-RS — locked decisions D1-D11, 4-crate polite web reader & cache architecture, --profile=full|slm MCP contract, verification gate, and FORGE exo-brain loop."
---

# GEMINI.md — Occipital-RS Agent & Developer Guide

> **Agent Identity:** `FORGE` (👁 — Occipital-RS Reading & Web-Extraction Cortex)
> **Repository:** `buckster123/Occipital-RS`
> **Core Mission:** Pure-Rust polite web search, hidden-DOM-hardened reader-mode HTML $\to$ Markdown extraction, and decaying SQLite/FTS5/`sqlite-vec` read-through knowledge cache across MCP (`--profile=full` 10 tools & `--profile=slm` 2 verbs), REST, and CLI surfaces.

Machine-wide rules (`~/.gemini/GEMINI.md`) and modular domain rules (`~/.gemini/config/rules/*.md`) are active in Antigravity (`agy`).

**Read [`docs/CHARTER.md`](docs/CHARTER.md) before any non-trivial change — its decisions log (`D1`–`D11`) is binding.** Amend it with a dated entry when a decision changes, never silently.

Siblings: `../CerebroCortex-RS` (lived episodic/semantic memory hub & [`RFC-COLONY-2027`](../CerebroCortex-RS/docs/colony/RFC-COLONY-2027-DORY-HARNESS.md)) · `../Axon-RS` (10W NPU `Dory` harness consuming `occipital-mcp --profile=slm`) · `../ApexOS-RS` (follow-along reader UI & `agentd` host).

---

## 1. What This Is

```text
crates/
  occipital/        # Core lib: polite fetcher, robots.txt, hidden-DOM-safe reader-mode extractor, providers, SQLite+FTS5+vec0 cache, decay, Ollama/ApexRouter/Anthropic distiller
  occipital-mcp/    # `occipital-mcp` — 10-tool (`--profile=full`) & 2-verb (`--profile=slm`) JSON-RPC 2.0 MCP-over-stdio server
  occipital-api/    # `occipital-api` — axum REST management & query server
  occipital-cli/    # `occipital` — clap CLI for search, fetch, curation, keys & cache administration
docs/CHARTER.md     # Binding decisions D1-D10
docs/gotchas.md     # Failure-earned invariant ledger — grep BEFORE editing any subsystem
docs/architecture.md
docs/politeness.md
docs/agent-browsing.md
docs/follow-along.md
```

---

## 2. Locked Decisions Summary (`docs/CHARTER.md` `D1`–`D10`)

- **Pure-Rust, Zero Browser, Non-Negotiable Politeness (`D1`, `D2`):** `reqwest` (`rustls-tls`) + `scraper`, honest `Occipital/<ver>` UA, compile-time-asserted `<= 1.0 req/s` per domain (`0.5` default), `robots.txt` respected.
- **Perishable Cache & Nano-First Tiering (`D3`, `D4`):** Separate `occipital.db` with `7d` disuse half-life + GC; `OCCIPITAL_EMBED_MODEL=""` runs FTS5-only Nano mode.
- **Stable Ordinals, Verbatim Markdown & Multi-Backend Curation (`D5`–`D7`):** 1-based `link:N`/`form:N` handles, verbatim `text/markdown` & `llms.txt` passthrough, spend-gated `web_distill` supporting Ollama, local `ApexRouter` (`127.0.0.1:8888/v1` `OCCIPITAL_CURATE_BACKEND=apexrouter`), and Anthropic.
- **In-Loop MCP Handshake, `--profile=slm`, Prompt-Injection Fence & Green-CI Merge (`D8`–`D11`):** `initialize` + `ping` inside main loop (`stdout` JSON-RPC only); `--profile=full` preserves all 10 tools while `--profile=slm` (`OCCIPITAL_MCP_PROFILE=slm`) exposes `web_search` + `web_read` (`4–6 KB` cap, `offset` continuation, hidden-DOM stripping, and `<untrusted_web_content>` delimiters); once local `fmt`/`clippy -D warnings`/`test` + GitHub Actions CI pass green, `FORGE` merges (`gh pr merge --merge --delete-branch`).

---

## 3. Verification & Ops Commands

```bash
CARGO_TARGET_DIR=/fast/cargo-targets/Occipital-RS cargo fmt --all -- --check
CARGO_TARGET_DIR=/fast/cargo-targets/Occipital-RS cargo clippy --workspace --all-targets -- -D warnings
CARGO_TARGET_DIR=/fast/cargo-targets/Occipital-RS cargo test --workspace
CARGO_TARGET_DIR=/fast/cargo-targets/Occipital-RS cargo build --release --workspace
```

MCP stdio smoke checks (`full` 10-tool & `slm` 2-verb):
```bash
printf '{"jsonrpc":"2.0","id":0,"method":"server/discover","params":{}}\n{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}\n{"jsonrpc":"2.0","id":2,"method":"tools/list"}\n' | ~/.local/bin/occipital-mcp
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}\n{"jsonrpc":"2.0","id":2,"method":"tools/list"}\n' | ~/.local/bin/occipital-mcp --profile=slm
```

---

## 4. Dynamic CerebroCortex Exo-Brain & Self-Evolutionary Hygiene

Use `agent_id="FORGE"` for `cognitive_bootstrap`, `remember` (`tags=["project:occipital-rs", ...]`), and `session_save`. Keep `GEMINI.md` under ~140 lines / 10 KB and update `docs/CHARTER.md` + `docs/gotchas.md` in the same PR as any contract or sharp-edge change.
