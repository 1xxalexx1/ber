# Building an Agent Harness in Rust (Model-Agnostic & Efficient)

> From-scratch notes for ber: the harness is a clean separable thing. Build it as
> its own crate, prove the loop works, then bolt it into ber as a module.

---

## Part 1 — The Harness: core design

### The one insight that makes it "model-agnostic"

An agent is **not** model magic. It's a **loop** that happens to call an LLM. The
model part is just one function: *give me a list of messages, hand me back a reply
(and maybe some tool calls)*. Everything else — tool execution, conversation state,
stopping conditions — is plain Rust that never knows which model it's talking to.

The trick that kills 90% of the model-agnostic problem: **talk to the
OpenAI-compatible HTTP endpoint**. It's the lingua franca. OpenRouter, Ollama,
llama.cpp server, vLLM, and most clouds all speak it. Your harness ships *one*
client for one wire format, and "switching models" becomes changing a base URL +
model name — not code.

### Layer 1 — your own message/tool types

Don't import any provider's types into your core. Define serde structs that mirror
the OpenAI shapes (those are the ABI):

```rust
#[derive(Serialize, Deserialize, Clone)]
pub struct Message {
    pub role: Role,                              // system | user | assistant | tool
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ToolCall { pub id: String, pub function: ToolCallFunction }
#[derive(Serialize, Deserialize, Clone)]
pub struct ToolCallFunction { pub name: String, pub arguments: String } // JSON

#[derive(Serialize, Deserialize, Clone)]
pub struct ToolDef { pub name: String, pub description: String, pub parameters: serde_json::Value }
```

These four structs + a `ChatRequest { messages, tools, model, ... }` and a
`ChatResponse { content, tool_calls }` are your entire interface.

### Layer 2 — the Backend trait

This is the seam that gives you model-agnosticism *and* lets you test without a
network:

```rust
pub trait Backend {
    type Stream: Stream<Item = Result<Chunk>>;
    async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse>;
    async fn stream(&self, req: &ChatRequest) -> Result<Self::Stream>;
}
```

Implement it once against the OpenAI-compatible HTTP API (`reqwest` + `serde_json`
+ `reqwest-eventsource` for SSE). Then — gold for testing — implement a
**`MockBackend`** that just returns canned replies. The whole harness gets
unit-tested offline with zero tokens.

### Layer 3 — the agent loop (the actual "harness")

```rust
pub async fn run<B: Backend>(b: &B, reg: &ToolRegistry, user: String) -> Result<String> {
    let mut msgs = vec![Message::system(SYSTEM_PROMPT.to_owned()), Message::user(user)];
    for _ in 0..MAX_TURNS {                                   // hard cap, always
        let resp = b.chat(&ChatRequest { messages: msgs.clone(), tools: reg.defs() }).await?;
        if resp.tool_calls.is_empty() { return Ok(resp.content); }
        for call in resp.tool_calls {                         // run tools, feed back results
            let out = reg.call(&call.function.name, &call.function.arguments).await?;
            msgs.push(Message::tool(call.id, call.function.name, out));
        }
    }
    bail!("hit max turns")
}
```

That's 90% of an agent. The `reg.call` part needs an argument-parse step:
deserialize the JSON args into the tool's expected type, and if it fails, *feed the
error back to the model as a tool result* instead of crashing — good agents recover
that way.

ToolRegistry design: a name → closure map, plus a small proc-macro so a function
annotated like `#[tool("sum two numbers")]` auto-generates its `ToolDef` (JSON
schema from the signature). There are crates for this (`tool-macro`,
`agent-tools`) — or hand-roll, it's not much.

### Layer 4 — efficiency (non-negotiables)

- **Stream tokens** via SSE and push deltas straight to ber's TUI as they arrive.
  Never block on a full completion — the single biggest perceived-speed win, and
  almost free.
- **Parallel tool calls**: the OpenAI format lets a model emit multiple
  `tool_calls` in one reply — `tokio::join!` them against a common res.
- **Tool choice guard**: keep tool *definitions* (the JSON schemas) out of what
  you re-send in later turns — only definitions and conversation, not duplicated
  system prompt bloat. Trim/summarize old turns when context grows.
- **Token/usage accounting** from the response `usage` field, so ber can show cost
  — you're on OpenRouter, so spend visibility matters.
- Compile-time: make core types `Clone + Send + Sync`, keep the loop `Send`, and
  it'll play nice with ber's TUI thread model (model calls go in a `tokio::spawn`,
  TUI stays on the main thread).

### The crate stack (thin on purpose)

- `tokio`, `reqwest` (with `json`, `stream`, `rustls-tls`), `serde`/`serde_json`,
  `futures` for `Stream`, `reqwest-eventsource` for SSE, `thiserror` for errors.
  That's it. Keep it lean — ber's whole ethos.

### Concrete resources

- **`genai` crate** (crates.io/crates/genai) — the one Rust crate that's genuinely
  model-agnostic: unified `ChatRequest` over OpenAI, Anthropic, Gemini, Ollama,
  OpenRouter, Groq, etc. Read its source even if you roll your own — it's the best
  reference for the trait + provider-adapter pattern.
- **`async-openai`** (crates.io/crates/async-openai) — cleanest implementation of
  the OpenAI wire format + SSE streaming in Rust. Steal its request/response
  structs and its `Stream` handling.
- **OpenAI API reference → "Tool calling" and "Streaming"** (platform.openai.com)
  — the canonical spec your wire format mirrors.
- **ReAct / agent-loop writeups** — the loop above *is* the pattern; a quick read
  on "function calling loop" / ReAct grounds why it works.
- **JSON Schema** (json-schema.org) — for writing tool `parameters`. Keep schemas
  strict; sloppy schemas are the #1 cause of broken tool calls.

### Suggested first practice sequence

Build in this order, all unit-tested offline first:
1. `Backend` trait
2. One OpenAI-compat provider + `MockBackend`
3. The agent loop
4. Then wire the real OpenRouter call + one tool

---

## Part 2 — How Tool Calls Actually Work

> No magic. The model never calls anything. The dirty secret: an LLM is a text
> generator. It cannot open a file, hit a network, or run code. **Your program
> does all the execution.** The model's only power: emit a *specific, pre-agreed
> JSON shape* your code recognizes and acts on.
>
> "Tool calling" is a **structured-text negotiation loop**, not any kind of
> function-call mechanism: you and the model agree on a JSON format; when the model
> wants help it stops writing prose and writes a JSON "request for action";
> your harness parses it, runs the action, and stuffs the result back into the
> conversation.

### Step by step

**1. You declare the tools.** In the request, send an array of `ToolDef`s — name,
description, and a JSON Schema describing the arguments:

```json
[
  {
    "name": "sum",
    "description": "Add two numbers",
    "parameters": {
      "type": "object",
      "properties": {
        "a": { "type": "number" },
        "b": { "type": "number" }
      },
      "required": ["a", "b"]
    }
  }
]
```

These are **tokens in the prompt**, same as any instruction. The model "knows" the
tool only because this text is in front of it — it's not wired in, it's *described*.
That's why `description` matters so much: it's the model's only hint about when the
tool applies.

**2. The model decides "I need help" and answers in JSON.** If the next token would
be a normal answer, it continues in prose. But if its internal reasoning says "I
should delegate this", it instead produces JSON shaped like:

```json
{
  "role": "assistant",
  "content": null,
  "tool_calls": [
    {
      "id": "call_abc123",
      "type": "function",
      "function": { "name": "sum", "arguments": "{\"a\":2,\"b\":3}" }
    }
  ]
}
```

*(To the model, these brackets/keys are just more generated tokens — which is
exactly why models sometimes vomit malformed JSON or hallucinate tool names. It's
text generation, after all.)*

**3. Your harness catches it.** `resp.tool_calls` is non-empty, so your Rust code —
*the harness, not the model* — parses `name` = "sum", parses `arguments` (a JSON
string) into `{a: 2, b: 3}`, and dispatches to your actual
`fn sum(a: f64, b: f64) -> f64`. This is the one and only point where real
computation happens.

**4. You hand the result back as a "tool" role message:**

```json
{
  "role": "tool",
  "tool_call_id": "call_abc123",
  "content": "5"
}
```

The `tool_call_id` links this result to the specific call — how the model knows
*which* request this answer belongs to (matters when it made several parallel
calls).

**5. Loop.** Now the model sees: history + its own JSON request + "5". It either
emits another tool call (chain) or finally writes its prose answer, which your
harness returns. `content` is null on tool-call turns, so "did it call a tool?" and
"is it done?" are two mutually exclusive signals — that's your loop condition.

### Why it feels like magic (and the parts that *are* hard)

The magic is purchased by two genuine difficulties:

1. **Getting the model to emit valid JSON with the right names and right argument
   types.** Genuinely fragile — this is why OpenAI pushed tool calling as a
   *dedicated, schema-constrained feature* instead of "just prompt it", and why you
   must **validate** arguments (the failing-parse → feed-the-error-back step). Most
   agent bugs live here.

2. **Climbing one rung of abstraction:** the model doesn't "know" it called
   anything — the whole correspondence is maintained by *your* message list
   (assistant JSON turn ↔ tool result turn, joined by `tool_call_id`). Screw that
   up and the model gets confused fast.

### The one-line summary

> The model writes a memo asking for something; your code reads the memo, does the
> thing, and writes a reply-memo back. The LLM is a bureaucrat who fills out forms;
> you're the clerk who actually does the work.
