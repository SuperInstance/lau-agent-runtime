# lau-agent-runtime

> Self-compiling agent runtime — agents build their own interpreters, compilers, and runtimes

## What This Does

Self-compiling agent runtime — agents build their own interpreters, compilers, and runtimes. Part of the PLATO/LAU ecosystem — a mathematically rigorous framework for building educational agents that learn, teach, and evolve.

## The Key Idea

This crate implements the core abstractions needed for its domain, with a focus on correctness, composability, and conservation guarantees. Every public type is serializable (serde), every algorithm is tested, and every invariant is verified.

## Install

```bash
cargo add lau-agent-runtime
```

## Quick Start

See the API Reference below for complete usage. Key entry points:

```rust
use lau_agent_runtime::*;
// See types and methods below for complete usage
```

## API Reference

```rust
pub struct RuntimeId(pub String);
pub enum Value 
    pub fn is_truthy(&self) -> bool 
    pub fn as_f64(&self) -> Option<f64> 
    pub fn as_str(&self) -> Option<&str> 
    pub fn type_name(&self) -> &'static str 
pub enum Instruction 
    pub fn energy_cost(&self) -> f64 
pub struct RuntimeResult 
    pub fn ok(output: Value, energy: f64, instrs: u32) -> Self 
    pub fn fail(output: Value, energy: f64, instrs: u32) -> Self 
pub struct StepResult 
pub struct RuntimeSnapshot 
pub struct MiniRuntime 
    pub fn new(name: &str, domain: &str, budget: f64) -> Self 
    pub fn register_builtin(&mut self, name: &str, func: BuiltinFn) 
    pub fn compile(&mut self, source: &str) -> Result<Vec<Instruction>, String> 
    pub fn execute(&mut self) -> Result<RuntimeResult, String> 
    pub fn step(&mut self) -> Result<StepResult, String> 
    pub fn call(&mut self, function: &str, args: Vec<Value>) -> Result<Value, String> 
    pub fn save_state(&self) -> RuntimeSnapshot 
    pub fn load_state(&mut self, snapshot: &RuntimeSnapshot) 
    pub fn is_conserved(&self) -> bool 
    pub fn abstraction_level(&self) -> u32 
    pub fn reset(&mut self) 
pub struct RuntimeCompiler;
    pub fn compile_source(source: &str) -> Result<Vec<Instruction>, String> 
    pub fn compile_task(task: &str, domain: &str, budget: f64) -> MiniRuntime 
pub struct AbstractionLevel 
pub struct AbstractionLayer 
    pub fn new() -> Self 
    pub fn promote(&mut self, description: &str) 
    pub fn current_level(&self) -> u32 
    pub fn tokens_saved(&self) -> u64 
    pub fn add_savings(&mut self, tokens: u64) 
    pub fn record_runtime_built(&mut self) 
    pub fn progress_report(&self) -> String 
pub struct ShellStatus 
pub struct AgentShell 
    pub fn new(agent_id: &str, budget: f64) -> Self 
    pub fn build_runtime(&mut self, task: &str, domain: &str) -> RuntimeId 
    pub fn activate(&mut self, runtime_id: &RuntimeId) 
    pub fn execute(&mut self) -> Result<RuntimeResult, String> 
    pub fn deactivate(&mut self) 
    pub fn list_runtimes(&self) -> Vec<(&RuntimeId, &str, u32)> 
    pub fn shell_status(&self) -> ShellStatus 
    pub fn active_runtime_mut(&mut self) -> Option<&mut MiniRuntime> 
```

## How It Works

Read the source in `src/` for full implementation details. All algorithms are documented with inline comments explaining the mathematical foundations.

## The Math

This crate implements formal mathematical constructs. See the source documentation for theorem statements and proofs of correctness.

## Testing

**68 tests** covering construction, serialization, correctness properties, edge cases, and composability with other lau-* crates.

## License

MIT
