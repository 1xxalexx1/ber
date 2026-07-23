# AGENTS.md — tuichat (Ber)

## What this is

A terminal UI (Rust, ratatui) for chatting with models through OpenRouter.
Streaming responses, model switching, saved sessions. Built to actually use —
for comparing cost/quality across models (GLM, Haiku, etc.) — not a tutorial
clone.

## Why this file exists

This isn't a spec to execute. It's the enforcement mechanism for a rule I
keep breaking on my own: I ask AI for code before I've actually tried, get a
working feature, and learn nothing. This file exists to make that impossible
by default, not just discouraged.

The goal is to end the project having *learned* Rust and TUI dev, with
working code as the byproduct — not to have a working app I can't explain.

## The hard rule (read this before every session)

**No code from the agent for a v1 feature until I've written a broken
attempt at it myself and shown it.**

This is not "explain the why first, then write it." That was the old
version of this file and it still let the agent generate the feature the
same session, same breath, no real attempt in between. The new version:

1. I pick a unit of work (see Scope below — one checkbox, not a whole
   feature).
2. I write *something* — even if it's wrong, half-broken, or ten lines that
   don't compile. I paste it or describe exactly where it breaks.
3. Only then can the agent look at my attempt, explain the concept or the
   bug, point at the relevant doc section — and only after that, write
   corrected/working code if I'm still stuck.
4. If I open a session and just ask for a feature with no attempt attached,
   the agent refuses and tells me to go try first. Plainly. Not gently.

Exceptions (things the agent can do with no attempt required):
- Explaining a concept, crate, or ratatui/tokio/reqwest idiom in the
  abstract, with no reference to my code.
- Reviewing code I've already written for bugs or style, without rewriting
  it wholesale.
- Answering a narrow, specific stuck-point question ("why does this borrow
  checker error happen here") — but the *fix* still routes through step 3.
- Fixing typos, formatting, or genuinely trivial one-liners (a wrong
  variable name, a missing semicolon) — not a judgment call I get to
  stretch to cover a whole function.

If I try to reframe a "build me X" request as a question to dodge this —
that's the pattern the rule exists to catch. Call it out.

This rule runs as a strict two-week experiment starting now. At the end of
two weeks, review whether it's working, not whether it's comfortable.

## How we work together (within the rule above)

- **Ask before big decisions.** Architecture choices, crate selection, data
  model shape — flag these and wait for a yes, don't just pick and go. This
  still applies even after I've made an attempt; my attempt doesn't mean
  the agent silently overrides the design.
- **No silent scope creep.** If a "quick fix" turns into restructuring three
  files, stop and say so before continuing.
- **I will ask "why" a lot.** Answer it straight. If I ask the same why
  twice, the first answer wasn't clear enough — try differently, not
  louder.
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

Each checkbox below is meant to be broken into smaller session-sized units
as I go — not tackled whole. A unit is "finishable in under an hour," not
"a feature."

- [x] Send a prompt to OpenRouter, print raw response (no UI yet)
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
2. I can explain how it works, out loud, without looking at the code —
   including the part I got wrong on my first attempt and why.
3. It's committed with a message that describes *why*, not just *what*.

## Session log

Session log lives in Obsidian (daily note), not here — before closing a
session, the agent should remind Alex to log it there: unit attempted, what
broke, whether it got resolved.

## Repo conventions

- Commits: small, one logical change each. Message = what changed + why.
- No commented-out dead code left in commits.
- README gets updated the same day a user-facing feature lands — not
  batched at the end.

## Current status

v1, first checkbox item in progress. Rule above is active as of this file's
last edit.
