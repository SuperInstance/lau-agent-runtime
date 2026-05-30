# lau-agent-runtime

A self-compiling agent runtime layer. Agents build their own mini-runtimes specific to their current task domain, compile workflows into bytecode, and operate at higher abstraction levels — saving tokens and being more present with the user.

## Concept

A journeyman blacksmith doesn't think about how to hold the hammer. A journeyman agent doesn't think about how to call an API. It builds a mini-runtime specific to its current task domain, compiles its workflow into that runtime, and operates at a higher abstraction level.

## Architecture

- **`RuntimeId`** — Unique identifier for mini-runtimes
- **`MiniRuntime`** — Task-specific execution environment with custom bytecode, builtins, memory, and energy budget
- **`Instruction`** — Bytecode enum (Push, Pop, Call, Store, Load, JumpIf, Return, EnergyCheck, Delegate, Observe, Assert)
- **`Value`** — Runtime values (Number, Text, Bool, List, Map, Null, Reference)
- **`RuntimeCompiler`** — Compiles DSL source and task descriptions into mini-runtimes with pre-built patterns
- **`AbstractionLayer`** — Tracks how the agent abstracts over time (levels, tokens saved)
- **`AgentShell`** — The agent's workspace interface for building, activating, and executing runtimes

## Usage

```rust
use lau_agent_runtime::*;

let mut shell = AgentShell::new("my-agent", 1000.0);
let id = shell.build_runtime("monitor sensors", "iot");
shell.activate(&id);
let result = shell.execute().unwrap();
```

## License

MIT
