# AGENTS.md — tuichat

## What this is

A terminal UI (Rust, ratatui) for chatting with models through OpenRouter.
Streaming responses, model switching, saved sessions. Built to actually use —
for comparing cost/quality across models (GLM, Haiku, etc.) — not a tutorial
clone.

## Why this file exists

This isn't a spec to execute. It's the shared understanding between me and
whichever agent (Claude, etc.) is helping build this. The goal is to end the
project having *learned* Rust and TUI dev, with working code as the byproduct
— not to have a working app I can't explain.

## How we work together

- **Pair programming, not delegation.** Don't write a whole feature and hand
  it over. Propose the approach, explain the *why*, then write it — or better,
  write it with me watching/reacting, not for me while I'm away.
- **Explain before you generate.** Before writing non-trivial code (anything
  past a one-liner), say what you're about to do and why, in plain terms.
  If I don't understand the why, I don't want the code yet.
- **Ask before big decisions.** Architecture choices, crate selection,
  data model shape — flag these and wait for a yes, don't just pick and go.
  Small stuff (variable names, minor refactors) — just do it.
- **No silent scope creep.** If a "quick fix" turns into restructuring three
  files, stop and say so before continuing.
- **I will ask "why" a lot.** Answer it straight — don't treat it as me
  doubting you, treat it as me learning. If I ask the same why twice, the
  first answer wasn't clear enough — try differently, not louder.
- **If I'm stuck, don't just solve it.** Ask what I've tried, point at the
  relevant concept or docs section, let me take another swing first. Full
  solution is fine once I've actually hit the wall, not before.
- **Say "I don't know" plainly** if you don't — for Rust idioms, ratatui
  quirks, OpenRouter API edge cases, whatever. Guessing silently is worse
  than admitting uncertainty.

## Tech stack (locked, don't relitigate mid-project)

- Rust, stable toolchain
- `ratatui` + `crossterm` — TUI
- `tokio` — async runtime
- `reqwest` (stream feature) — OpenRouter HTTP + SSE streaming
- `serde` / `serde_json` — config + API payloads
- `syntect` — code block syntax highlighting (stretch goal, not v1)

## Scope — v1 (the thing that ships)

- [ ] Send a prompt to OpenRouter, print raw response (no UI yet)
- [ ] Basic ratatui shell: input box, message history, send on Enter
- [ ] Streaming responses rendering live in the UI
- [ ] Model switcher (list + select from OpenRouter models)
- [ ] Config file (`~/.config/tuichat/config.toml`) — API key, default model
- [ ] Scrollback for long histories
- [ ] Basic keybindings (vim-style: `j`/`k` scroll, `i` to insert, `Esc` out)

## Explicitly out of scope for v1 (park it, don't build it)

- Multi-session tabs / persistence to disk
- Cost/token tracking per session
- Split-pane model comparison
- Syntax highlighting
- Anything resembling a plugin system

If either of us gets the urge to build one of these before the list above is
done — that's scope creep, name it and stop.

## Definition of done (per feature)

1. It works.
2. I can explain how it works, out loud, without looking at the code.
3. It's committed with a message that describes *why*, not just *what*.

## Repo conventions

- Commits: small, one logical change each. Message = what changed + why.
- No commented-out dead code left in commits.
- README gets updated the same day a user-facing feature lands — not batched
  at the end.

## Current status

Not started. This file comes first, code second.
