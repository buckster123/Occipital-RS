# Occipital-RS — Charter & Binding Decisions

> **Status:** Active Operating Charter (`2027-01-01` Colony Refresh)
> **Authority:** Binding across all contributors and AI coding agents (`FORGE`). Amend deliberately with a dated entry when reality changes — never drift silently in code.

---

## Scope & Mission

`Occipital-RS` is the pure-Rust reading & web-extraction cortex of the Apex garden (`Axon-RS`, `ApexOS-RS`, `CerebroCortex-RS`, `Hadron-RS`). It provides polite, robots-respecting web search and reader-mode HTML $\to$ Markdown extraction backed by a decaying SQLite + FTS5 + `sqlite-vec` read-through knowledge cache across MCP (`occipital-mcp`), REST (`occipital-api`), and CLI (`occipital-cli`) surfaces — with zero headless browser or Chromium dependency.

---

## Binding Decisions Log (`D1`–`D11`)

- **`D1` — Pure-Rust Zero-Browser Core (`2026-06-18`):** 100% pure-Rust workspace (`occipital`, `occipital-mcp`, `occipital-api`, `occipital-cli`) using `reqwest` (`rustls-tls`) + `scraper`. Never embed Chromium, WebKit, or a JS engine in core.
- **`D2` — Non-Negotiable Politeness (`2026-06-18`):** Honest identifiable `User-Agent` (`Occipital/<ver>`), compile-time-guarded conservative defaults (`<= 1.0 req/s` per domain, `0.5` default, bounded global concurrency, `>= 30 s` Nano-safe fetch timeout), and `robots.txt` enforcement (`OCCIPITAL_RESPECT_ROBOTS=1`).
- **`D3` — Perishable Read-Through SQLite Cache (`2026-06-25`):** Separate SQLite DB (`occipital.db`) from `CerebroCortex-RS` (external world vs. lived agent experience) using conditional `ETag`/`If-Modified-Since` refreshes, exponential disuse decay (`7d` default half-life), and periodic GC pruning of unpinned stale pages.
- **`D4` — Nano-First Tiering (`2026-07-01`):** `OCCIPITAL_EMBED_MODEL=""` degrades cleanly to FTS5 keyword recall with ~0 extra RSS; `BAAI/bge-small-en-v1.5` unlocks `sqlite-vec` ANN semantic recall on Micro+ nodes.
- **`D5` — Stable Element Ordinals & Deliberate POST Semantics (`2026-07-26`):** `Page::links` and `Page::forms` carry stable 1-based full-document ordinals (`link:N`, `form:N`). `GET` forms ride the read-through cache; `POST` submissions are deliberate-only, never auto-retried, and held only as short-lived `result:<id>` working-memory handles.
- **`D6` — Verbatim Markdown Passthrough & Verified Alternates (`2026-07-27`):** Declared `text/markdown` and `text/plain` (`llms.txt`) bodies bypass HTML whitespace collapsing so Markdown syntax and link graphs survive verbatim; `<link rel="alternate" type="text/markdown">` alternates are validated for plausible hosts before reporting.
- **`D7` — Spend-Gated Multi-Backend Knowledge Curation (`2026-07-28`, amended `2027-01-01`):** `web_distill` is explicit-only by default (`OCCIPITAL_AUTO_DISTILL=off`) and supports local Ollama, local `ApexRouter-RS` / OpenAI-compatible endpoints (`127.0.0.1:8888/v1` `dory-npu`, stripping leading `<think>...</think>` blocks before JSON extraction), and optional Anthropic fallback.
- **`D8` — Sacred Stdio & In-Loop MCP Handshake (`2026-06-18`, amended `2027-01-01`):** Hand-rolled newline-delimited JSON-RPC 2.0 (`"2024-11-05"` / `"2025-03-26"`) with `tracing` strictly on `stderr` and `initialize` + `ping` handled inside the main frame loop behind an `initialized: bool` guard so `agy` `server/discover` pre-probes succeed cleanly.
- **`D9` — Dual `--profile=full|slm` Surface (`2027-01-01`, `RFC-COLONY-2027` `Wave 1B`):** Default `occipital-mcp` (`--profile=full`) preserves all 10 tools unchanged, while `--profile=slm` (`OCCIPITAL_MCP_PROFILE=slm`) exposes 2 compact SLM verbs (`web_search` + `web_read` supporting URLs, `link:N`, `search:N`, and `recall:<query>`, `< 680` schema bytes / `<= 135` tokens) tailored for 4B–8B NPU harnesses (`Axon-RS`).
- **`D10` — Hidden-DOM Honeypot Stripping & Untrusted Web Content Fencing (`2027-01-01`, `RFC-COLONY-2027` Guard 3):** Reader-mode HTML extraction strips hidden DOM subtrees (`hidden`, `aria-hidden="true"`, `display:none`, `visibility:hidden`, `opacity:0`, `font-size:0`), and `--profile=slm` `web_read` windows content to `4–6 KB` (`4,800` chars default with `offset` continuation), neutralizes closing tag breakouts, and wraps external prose in `<untrusted_web_content>` non-instruction delimiters.
- **`D11` — Trunk-Based PR Slices & Green-CI Merge Authority (`2027-01-01`):** Feature slices branch off fresh `origin/main` (`feat/…`, `fix/…`, `docs/…`), never force-push or amend pushed commits, and once local `fmt`/`clippy -D warnings`/`test` + GitHub Actions CI pass green, `FORGE` has autonomous merge authority (`gh pr merge --merge --delete-branch`).
