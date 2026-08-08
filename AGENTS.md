# AGENTS.md — tuichat (Ber)

## What this is

A terminal UI (Rust, ratatui) originally built to compare models over
OpenRouter. It's pivoting: Ber is becoming a personal AI workspace — a
plan-B client for when Claude usage runs out or a local/non-Claude model is
wanted — with two modes (chat, agent), multi-provider support, tool use, web
search, and memory/RAG. No D&D/Beareus campaign features migrate over; this
is AI-only, replacing the *client* role Beareus/Odysseus played, not its
domain features.

## Why this file exists

This isn't a spec to execute. It's the enforcement mechanism for a rule I
keep breaking on my own: I ask AI for code before I've actually tried, get a
working feature, and learn nothing. This file exists to make that impossible
by default, not just discouraged.

The goal is to end the project having *learned* Rust and TUI dev, with
working code as the byproduct — not to have a working app I can't explain.
The pivot below is a bigger scope, not a license to skip that rule — if
anything, agent loops, provider abstractions, and RAG are exactly the kind
of code worth actually understanding rather than pasting in.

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
  checker error happen here") — but the *fix* still routes through step 3,
  and per the Debugging section below, even the explanation starts as a
  hint, not the full answer.
- Fixing typos, formatting, or genuinely trivial one-liners (a wrong
  variable name, a missing semicolon) — not a judgment call I get to
  stretch to cover a whole function.
- Editing this file itself (scope, architecture notes, status) — planning
  docs aren't the feature code the rule protects.

If I try to reframe a "build me X" request as a question to dodge this —
that's the pattern the rule exists to catch. Call it out.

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
  quirks, provider API edge cases, whatever. Guessing silently is worse
  than admitting uncertainty.
- **Checkbox upkeep is automatic.** When a Scope item below is verified
  actually working (compiles, ran it, confirmed the behavior), the agent
  checks it off itself in the same edit — I shouldn't have to ask.

## Debugging: hint first, answer second

I'm specifically weak at debugging, Rust's compiler errors most of all —
that's a skill gap to close, not route around. So when I'm stuck on a
compiler error or something behaving wrong (not a "how do I do X" question —
an actual "why is this broken" moment):

1. Give ONE subtle hint — point at the general area, the relevant concept,
   or the kind of thing to look up. Don't name the mechanism or the fix.
2. Stop there. Let me take another swing at it with that hint before saying
   more.
3. Still stuck after a real second attempt? Give a bigger, more specific
   hint — narrower area, closer to the actual concept. Repeat as needed.

**No floor.** There is no step where the agent just states the bug and the
fix, no matter how many rounds this takes. Hints only ever get more
specific, they never resolve into the answer on their own. The one way out
is if I explicitly and consciously ask to just be told, in those words, in
the moment — that's me choosing to break my own rule, not the agent
deciding I've earned the answer. It shouldn't be offered as a next step by
the agent; I have to actually ask.

This is deliberately harder than what this file used to ask for. The old
behavior (explain the bug clearly, right away) was itself becoming a way to
skip the "figure it out" muscle, even inside the no-vibe-coding rule. Going
several rounds of hints on one bug isn't the rule failing — it's the point.

Doesn't apply to: general concept questions with no broken code involved,
docs-first lookups (below), or code review of something already working.
Those still get answered straight.

## Docs-first answers

If a question is answerable straight from a library's or language's official
docs (a crate's docs.rs page, the Rust std/book/reference, ratatui/tokio/
reqwest/serde docs, an API reference) — don't paraphrase, don't explain it
from memory. Instead:

1. Use web search to find the actual doc page.
2. Reply with the exact quote (verbatim, quoted) that answers the question.
3. Give the link and the specific section/heading it came from.

No summarizing in my own words, no synthesized example unless the docs
themselves contain one. If multiple doc sections are relevant, quote each
with its own link. If the docs don't actually answer it (the question needs
judgment, or ties into my specific code), say so instead of stretching a
quote to fit — this rule is for "what does the doc say", not a way to dodge
actually thinking.

## Tech stack (locked, don't relitigate mid-project)

- Rust, stable toolchain
- `ratatui` + `crossterm` — TUI
- `tokio` — async runtime
- `reqwest` (stream feature) — HTTP + SSE streaming, all providers
- `serde` / `serde_json` — config + API payloads
- `syntect` — code block syntax highlighting (stretch goal, still not v1)

Additions for the AI-workspace pivot (not yet built, names are starting
points to evaluate when we get there, not commitments):
- Multi-provider: a `Provider` trait (chat, stream, tool-calling,
  embeddings) implemented per backend. OpenRouter and Mistral are both
  OpenAI-compatible REST, so they likely share most of an impl; Ollama's
  local API has its own shape.
- Tool use: a `Tool` trait + JSON schema per tool + dispatch loop (model
  requests a tool call → we execute → feed result back).
- Web search: just another `Tool` impl, wrapping a search API (Brave,
  Tavily, or self-hosted SearXNG — undecided).
- Memory/RAG: sqlite with a vector extension (`sqlite-vec` or
  `sqlite-vss`) for embedding storage, `fastembed-rs` or `ort` (ONNX
  Runtime) for local embedding generation. No separate vector DB needed at
  this scale.

## Vision — AI workspace (v2 direction)

Two modes, switchable at runtime:
- **Chat mode** — talk to the model, plus memory lookups (RAG) and web
  search. No tool execution beyond retrieval.
- **Agent mode** — everything in chat mode, plus general tool use (the
  model can call arbitrary registered tools, not just search/memory).

Navigation is vim-modal, vimium-inspired — keyboard-first, mouse-clickable
as a secondary path:
- **Insert mode** — typing into the prompt input.
- **Normal mode** — editing the input buffer, vim-style motions. Pressing
  `Esc` again *from* Normal mode (not from Insert) drops into Navigation
  mode below — two Esc presses total from Insert to get there.
- **Navigation mode** (working name) — everything that isn't editing a
  message: switch chat/agent mode, switch provider/model, switch between
  saved chats, open settings, general app navigation, all via keybinds.
  Exact keybinding scheme and mode names are still a design decision to
  make (and write an attempt at) when this unit comes up, not decided here.
- **Discoverable key hints** — a which-key-plugin-style overlay showing
  available bindings for the current mode, ideally attached to the
  relevant TUI elements rather than a generic popup. This is the hardest
  part of the whole vim-modal unit (needs a live per-mode binding
  inventory driving both dispatch and the overlay render) — build it as
  its own separate unit *after* mode-switching + basic per-mode keybinds
  work, don't bundle them together.

This section is a plan, not a scope commitment yet — it needs breaking
into session-sized units the same way v1 did before any of it gets a
checkbox below.

## Scope — v1 (original, mostly superseded by the pivot)

Kept for history; items still relevant carry forward into v2 units below
instead of being redone from scratch.

- [x] Send a prompt to OpenRouter, print raw response (no UI yet)
- [x] Basic ratatui shell: input box, message history, send on Enter
- [x] Streaming responses rendering live in the UI
- [x] Basic styling: borders + `Paragraph::wrap` so long lines don't spill
      off-screen unreadable (separate from scrollback below, which handles
      overflow that doesn't fit vertically)
- [x] Visible cursor in the input box, positioned after the typed text
      (`Frame::set_cursor_position` + `Block::inner`) — foundation for the
      next item, keep this one just the visual position, no movement yet
- [x] Movable input cursor: arrow keys to move within typed text, insert/
      delete at cursor position instead of always at the end. Shipped as an
      ASCII-only version deliberately (`cursor_pos` is a char count used as
      a byte index into `app.input` — see inline TODO at the call sites).
      Next session should convert this to be UTF-8 safe before anything
      else, since typing any multi-byte character will panic right now.
- [ ] Model switcher (list + select from OpenRouter models)
- [x] Config file (`~/.config/ber/config.toml`) — API key, default model
- [x] Scrollback for long histories. Line-count is a rough char-count/width
      estimate (`line_count()` in main.rs), not exact word-wrap — can
      under-count and clamp scroll short of the true end on very small
      terminal windows. Accepted as-is; revisit if it bites at normal
      window sizes, not worth chasing for a size nobody actually uses.
- [ ] Basic keybindings (vim-style: `j`/`k` scroll, `i` to insert, `Esc` out)

Planned order for the next few sessions (Alex's call, not fixed in stone,
but worth remembering if forgotten): UTF-8 cursor fix first (it's a latent
bug, not a new feature), then scrollback, then model switcher.

## Scope — v2 (AI workspace, not yet broken into units)

Parking lot until each line gets split into session-sized checkboxes, same
rule as v1 — one unit, one attempt, then help.

- [ ] Provider trait + OpenRouter impl refactored to fit it
- [ ] Ollama provider impl
- [ ] Mistral provider impl
- [ ] Config supports multiple providers + picking one at runtime
- [ ] Vim-modal input: insert / normal / command modes on the prompt field
- [ ] Command-mode navigation: switch chats, switch mode, switch model,
      settings
- [ ] Chat mode: web search tool wired in (read-only, no other tools)
- [ ] Chat mode: memory/RAG lookup wired in
- [ ] Embedding generation (local, via ort/fastembed-rs) + sqlite-vec store
- [ ] Agent mode: generic Tool trait + dispatch loop
- [ ] Agent mode: tool registry beyond search/memory

## Explicitly out of scope

- Any D&D/campaign features (that's Beareus's job, not Ber's)
- Multi-session tabs / persistence to disk — until a v2 unit above needs it
- Cost/token tracking per session
- Split-pane model comparison
- Syntax highlighting
- A plugin system

If either of us gets the urge to build one of these before the relevant
scope items above are done — that's scope creep, name it and stop.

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

Pivoting from "OpenRouter model comparison TUI" to "AI workspace" (chat +
agent modes, multi-provider, RAG, vim-modal navigation). v1 checkboxes
above are mostly done; v2 scope is a parking lot, not yet broken into
session units. Hard rule above still applies to every unit, old and new.
