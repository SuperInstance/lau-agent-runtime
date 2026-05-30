//! # lau-agent-runtime
//!
//! A self-compiling agent runtime layer. Agents build their own mini-runtimes
//! specific to their current task domain, compile workflows into bytecode, and
//! operate at higher abstraction levels — saving tokens and being more present.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static RUNTIME_COUNTER: AtomicU64 = AtomicU64::new(0);

// ---------------------------------------------------------------------------
// RuntimeId
// ---------------------------------------------------------------------------

/// Unique identifier for a mini-runtime.
#[derive(Debug, Clone, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeId(pub String);

impl fmt::Display for RuntimeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<&str> for RuntimeId {
    fn from(s: &str) -> Self {
        RuntimeId(s.to_string())
    }
}

// ---------------------------------------------------------------------------
// Value
// ---------------------------------------------------------------------------

/// Runtime values carried by the mini-VM.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum Value {
    Number(f64),
    Text(String),
    Bool(bool),
    List(Vec<Value>),
    Map(HashMap<String, Value>),
    #[default]
    Null,
    Reference(String),
}

impl Value {
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::Text(s) => !s.is_empty(),
            Value::List(v) => !v.is_empty(),
            Value::Map(m) => !m.is_empty(),
            Value::Reference(_) => true,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Text(s) => Some(s),
            _ => None,
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Number(_) => "Number",
            Value::Text(_) => "Text",
            Value::Bool(_) => "Bool",
            Value::List(_) => "List",
            Value::Map(_) => "Map",
            Value::Null => "Null",
            Value::Reference(_) => "Reference",
        }
    }
}


// ---------------------------------------------------------------------------
// Instruction
// ---------------------------------------------------------------------------

/// Bytecode instructions for the mini-runtime VM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Instruction {
    /// Push a value onto the stack.
    Push(Value),
    /// Pop the top value off the stack.
    Pop,
    /// Call a builtin function by name with N arguments.
    Call(String, u8),
    /// Store the top-of-stack into a named variable.
    Store(String),
    /// Load a named variable onto the stack.
    Load(String),
    /// Jump to instruction index if top-of-stack is falsy.
    JumpIf(usize),
    /// Return from the current execution.
    Return,
    /// Check remaining energy; halt if below threshold.
    EnergyCheck(f64),
    /// Delegate a sub-task to a named sub-agent.
    Delegate(String, String),
    /// Observe / read a named "vibe field" into the stack.
    Observe(String),
    /// Assert a conservation law (descriptive).
    Assert(String),
}

impl Instruction {
    /// Estimated energy cost per instruction type.
    pub fn energy_cost(&self) -> f64 {
        match self {
            Instruction::Push(_) => 0.1,
            Instruction::Pop => 0.05,
            Instruction::Call(_, _) => 1.0,
            Instruction::Store(_) => 0.1,
            Instruction::Load(_) => 0.1,
            Instruction::JumpIf(_) => 0.05,
            Instruction::Return => 0.05,
            Instruction::EnergyCheck(_) => 0.05,
            Instruction::Delegate(_, _) => 2.0,
            Instruction::Observe(_) => 0.3,
            Instruction::Assert(_) => 0.2,
        }
    }
}

// ---------------------------------------------------------------------------
// Results
// ---------------------------------------------------------------------------

/// Result of a full runtime execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeResult {
    pub success: bool,
    pub output: Value,
    pub energy_consumed: f64,
    pub instructions_executed: u32,
    pub abstractions_formed: Vec<String>,
    pub compilation_hints: Vec<String>,
}

impl RuntimeResult {
    pub fn ok(output: Value, energy: f64, instrs: u32) -> Self {
        RuntimeResult {
            success: true,
            output,
            energy_consumed: energy,
            instructions_executed: instrs,
            abstractions_formed: Vec::new(),
            compilation_hints: Vec::new(),
        }
    }

    pub fn fail(output: Value, energy: f64, instrs: u32) -> Self {
        RuntimeResult {
            success: false,
            output,
            energy_consumed: energy,
            instructions_executed: instrs,
            abstractions_formed: Vec::new(),
            compilation_hints: Vec::new(),
        }
    }
}

/// Result of a single step execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    pub instruction: Instruction,
    pub result: Value,
    pub energy_remaining: f64,
    pub done: bool,
}

// ---------------------------------------------------------------------------
// RuntimeSnapshot
// ---------------------------------------------------------------------------

/// Snapshot for save / restore of a mini-runtime's state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeSnapshot {
    pub id: RuntimeId,
    pub memory: HashMap<String, Value>,
    pub energy_used: f64,
    pub compilation_level: u32,
    pub created_at: u64,
}

// ---------------------------------------------------------------------------
// BuiltinFn
// ---------------------------------------------------------------------------

/// A domain-specific builtin function.
pub type BuiltinFn = fn(Vec<Value>) -> Value;

// ---------------------------------------------------------------------------
// MiniRuntime
// ---------------------------------------------------------------------------

/// A task-specific execution environment the agent builds for itself.
#[derive(Debug)]
pub struct MiniRuntime {
    pub id: RuntimeId,
    pub name: String,
    pub domain: String,
    pub instructions: Vec<Instruction>,
    pub builtins: HashMap<String, BuiltinFn>,
    pub memory: HashMap<String, Value>,
    pub energy_budget: f64,
    pub energy_used: f64,
    pub compilation_level: u32,
    // execution state
    stack: Vec<Value>,
    pc: usize,
    instructions_executed: u32,
}

impl MiniRuntime {
    pub fn new(name: &str, domain: &str, budget: f64) -> Self {
        let id = RuntimeId(format!("rt-{}-{}", name, RUNTIME_COUNTER.fetch_add(1, Ordering::Relaxed)));
        MiniRuntime {
            id,
            name: name.to_string(),
            domain: domain.to_string(),
            instructions: Vec::new(),
            builtins: HashMap::new(),
            memory: HashMap::new(),
            energy_budget: budget,
            energy_used: 0.0,
            compilation_level: 0,
            stack: Vec::new(),
            pc: 0,
            instructions_executed: 0,
        }
    }

    pub fn register_builtin(&mut self, name: &str, func: BuiltinFn) {
        self.builtins.insert(name.to_string(), func);
    }

    /// Compile a high-level source description into bytecode instructions.
    /// In this implementation we use a simple DSL parser; in a real system
    /// this would call an LLM to generate bytecode from natural language.
    pub fn compile(&mut self, source: &str) -> Result<Vec<Instruction>, String> {
        let instructions = RuntimeCompiler::compile_source(source)?;
        self.instructions = instructions.clone();
        self.compilation_level = (self.compilation_level + 1).min(3);
        Ok(instructions)
    }

    /// Execute all instructions until Return or end.
    pub fn execute(&mut self) -> Result<RuntimeResult, String> {
        self.pc = 0;
        self.stack.clear();
        self.instructions_executed = 0;
        let abstractions = Vec::new();
        let hints = Vec::new();

        loop {
            if self.pc >= self.instructions.len() {
                let output = self.stack.pop().unwrap_or(Value::Null);
                return Ok(RuntimeResult {
                    success: true,
                    output,
                    energy_consumed: self.energy_used,
                    instructions_executed: self.instructions_executed,
                    abstractions_formed: abstractions,
                    compilation_hints: hints,
                });
            }

            let step = self.step()?;

            if step.done {
                return Ok(RuntimeResult {
                    success: true,
                    output: step.result,
                    energy_consumed: self.energy_used,
                    instructions_executed: self.instructions_executed,
                    abstractions_formed: abstractions,
                    compilation_hints: hints,
                });
            }
        }
    }

    /// Execute a single instruction.
    pub fn step(&mut self) -> Result<StepResult, String> {
        if self.pc >= self.instructions.len() {
            return Ok(StepResult {
                instruction: Instruction::Return,
                result: Value::Null,
                energy_remaining: self.energy_budget - self.energy_used,
                done: true,
            });
        }

        let instr = self.instructions[self.pc].clone();
        let cost = instr.energy_cost();

        if self.energy_used + cost > self.energy_budget {
            return Err(format!(
                "Energy budget exhausted: used {:.2} / {:.2}",
                self.energy_used, self.energy_budget
            ));
        }

        self.energy_used += cost;
        self.pc += 1;
        self.instructions_executed += 1;

        let result = match &instr {
            Instruction::Push(v) => {
                self.stack.push(v.clone());
                v.clone()
            }
            Instruction::Pop => self.stack.pop().unwrap_or(Value::Null),
            Instruction::Call(name, argc) => {
                let n = *argc as usize;
                if self.stack.len() < n {
                    return Err(format!(
                        "Stack underflow for call {} (need {} args, have {})",
                        name,
                        n,
                        self.stack.len()
                    ));
                }
                let args: Vec<Value> = self.stack.drain(self.stack.len() - n..).collect();
                if let Some(func) = self.builtins.get(name) {
                    func(args)
                } else {
                    return Err(format!("Unknown builtin: {}", name));
                }
            }
            Instruction::Store(name) => {
                let v = self.stack.pop().unwrap_or(Value::Null);
                self.memory.insert(name.clone(), v.clone());
                v
            }
            Instruction::Load(name) => {
                let v = self.memory.get(name).cloned().unwrap_or(Value::Null);
                self.stack.push(v.clone());
                v
            }
            Instruction::JumpIf(target) => {
                let cond = self.stack.pop().unwrap_or(Value::Null);
                if !cond.is_truthy() {
                    self.pc = *target;
                }
                cond
            }
            Instruction::Return => {
                let v = self.stack.last().cloned().unwrap_or(Value::Null);
                return Ok(StepResult {
                    instruction: instr,
                    result: v,
                    energy_remaining: self.energy_budget - self.energy_used,
                    done: true,
                });
            }
            Instruction::EnergyCheck(threshold) => {
                let remaining = self.energy_budget - self.energy_used;
                if remaining < *threshold {
                    return Err(format!(
                        "Energy check failed: {:.2} < {:.2}",
                        remaining, threshold
                    ));
                }
                Value::Bool(true)
            }
            Instruction::Delegate(_agent, _task) => {
                // In a real system this would spawn a sub-agent.
                // Here we just record it in memory.
                let key = format!("delegated:{}", _task);
                self.memory
                    .insert(key.clone(), Value::Text(format!("delegated to {}", _agent)));
                Value::Text(key)
            }
            Instruction::Observe(field) => {
                let v = self.memory.get(field).cloned().unwrap_or(Value::Null);
                self.stack.push(v.clone());
                v
            }
            Instruction::Assert(_desc) => Value::Bool(true),
        };

        // If the instruction was a Call, push the result
        if matches!(instr, Instruction::Call(_, _)) {
            self.stack.push(result.clone());
        }

        Ok(StepResult {
            instruction: instr,
            result,
            energy_remaining: self.energy_budget - self.energy_used,
            done: false,
        })
    }

    /// Call a builtin directly.
    pub fn call(&mut self, function: &str, args: Vec<Value>) -> Result<Value, String> {
        if let Some(func) = self.builtins.get(function) {
            Ok(func(args))
        } else {
            Err(format!("Unknown builtin: {}", function))
        }
    }

    pub fn save_state(&self) -> RuntimeSnapshot {
        RuntimeSnapshot {
            id: self.id.clone(),
            memory: self.memory.clone(),
            energy_used: self.energy_used,
            compilation_level: self.compilation_level,
            created_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        }
    }

    pub fn load_state(&mut self, snapshot: &RuntimeSnapshot) {
        self.memory = snapshot.memory.clone();
        self.energy_used = snapshot.energy_used;
        self.compilation_level = snapshot.compilation_level;
    }

    /// Check conservation: energy used ≤ budget.
    pub fn is_conserved(&self) -> bool {
        self.energy_used <= self.energy_budget
    }

    /// How high is the agent operating? (compilation level)
    pub fn abstraction_level(&self) -> u32 {
        self.compilation_level
    }

    /// Reset execution state for re-running.
    pub fn reset(&mut self) {
        self.pc = 0;
        self.stack.clear();
        self.instructions_executed = 0;
        // keep energy_used for accounting, but caller may zero it
    }
}

// ---------------------------------------------------------------------------
// RuntimeCompiler
// ---------------------------------------------------------------------------

/// Compiles task descriptions into mini-runtimes.
pub struct RuntimeCompiler;

impl RuntimeCompiler {
    /// Compile a high-level source DSL into bytecode.
    ///
    /// DSL format: one instruction per line.
    ///   push <number|text|bool|null>
    ///   pop
    ///   call <name> <argc>
    ///   store <var>
    ///   load <var>
    ///   jump_if <addr>
    ///   return
    ///   energy_check <threshold>
    ///   delegate <agent> <task>
    ///   observe <field>
    ///   assert <description>
    pub fn compile_source(source: &str) -> Result<Vec<Instruction>, String> {
        let mut instructions = Vec::new();
        for (lineno, line) in source.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let instr = Self::parse_line(line)
                .ok_or_else(|| format!("Parse error on line {}: {}", lineno + 1, line))?;
            instructions.push(instr);
        }
        Ok(instructions)
    }

    fn parse_line(line: &str) -> Option<Instruction> {
        let parts: Vec<&str> = line.splitn(4, ' ').collect();
        match *parts.first()? {
            "push" => {
                let val_str = parts.get(1)?;
                let v = if *val_str == "null" {
                    Value::Null
                } else if *val_str == "true" {
                    Value::Bool(true)
                } else if *val_str == "false" {
                    Value::Bool(false)
                } else if let Ok(n) = val_str.parse::<f64>() {
                    Value::Number(n)
                } else {
                    // treat as text — strip quotes if present
                    let s = val_str
                        .strip_prefix('"')
                        .and_then(|s| s.strip_suffix('"'))
                        .unwrap_or(val_str);
                    Value::Text(s.to_string())
                };
                Some(Instruction::Push(v))
            }
            "pop" => Some(Instruction::Pop),
            "call" => {
                let name = (*parts.get(1)?).to_string();
                let argc: u8 = parts.get(2)?.parse().ok()?;
                Some(Instruction::Call(name, argc))
            }
            "store" => Some(Instruction::Store((*parts.get(1)?).to_string())),
            "load" => Some(Instruction::Load((*parts.get(1)?).to_string())),
            "jump_if" => {
                let addr: usize = parts.get(1)?.parse().ok()?;
                Some(Instruction::JumpIf(addr))
            }
            "return" => Some(Instruction::Return),
            "energy_check" => {
                let threshold: f64 = parts.get(1)?.parse().ok()?;
                Some(Instruction::EnergyCheck(threshold))
            }
            "delegate" => {
                let agent = (*parts.get(1)?).to_string();
                let task = parts.get(2).unwrap_or(&"").to_string();
                Some(Instruction::Delegate(agent, task))
            }
            "observe" => Some(Instruction::Observe((*parts.get(1)?).to_string())),
            "assert" => {
                let desc = if parts.len() > 1 {
                    parts[1..].join(" ")
                } else {
                    String::new()
                };
                Some(Instruction::Assert(desc))
            }
            _ => None,
        }
    }

    /// Build a complete MiniRuntime from a task description using pre-built patterns.
    pub fn compile_task(task: &str, domain: &str, budget: f64) -> MiniRuntime {
        let source = Self::pattern_for(task);
        let mut rt = MiniRuntime::new("compiled", domain, budget);
        if let Ok(instrs) = Self::compile_source(&source) {
            rt.instructions = instrs;
            rt.compilation_level = 1;
        }
        rt
    }

    /// Map task keywords to pre-built DSL programs.
    fn pattern_for(task: &str) -> String {
        let t = task.to_lowercase();
        if t.contains("sensor") || t.contains("monitor") {
            r#"
# monitor sensors pattern
load sensor_data
call read_sensors 0
store readings
call check_thresholds 1
store alerts
call report 1
return
"#
            .to_string()
        } else if t.contains("motor") || t.contains("control") {
            r#"
# control motor pattern
load target
call compute_error 1
store error
call adjust_pwm 1
store pwm
call verify 1
return
"#
            .to_string()
        } else if t.contains("crew") || t.contains("manage") {
            r#"
# manage crew pattern
call assess_task 0
store task_info
call pick_archetype 1
store archetype
call assign 1
store assignment
call monitor 1
return
"#
            .to_string()
        } else if t.contains("analy") || t.contains("data") {
            r#"
# analyze data pattern
call load_data 0
store data
call compute_statistics 1
store stats
call find_patterns 1
store patterns
call verify_conservation 1
return
"#
            .to_string()
        } else if t.contains("bridge") || t.contains("communic") {
            r#"
# bridge communication pattern
call connect 0
store conn
call handshake 1
store session
call send 1
store sent
call receive 0
store received
call verify 1
call disconnect 0
return
"#
            .to_string()
        } else {
            // Generic
            r#"
push null
return
"#
            .to_string()
        }
    }
}

// ---------------------------------------------------------------------------
// AbstractionLayer
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbstractionLevel {
    pub level: u32,
    pub description: String,
    pub runtimes_built: u32,
    pub tokens_saved: u64,
}

/// Tracks how the agent abstracts over time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbstractionLayer {
    pub layers: Vec<AbstractionLevel>,
}

impl AbstractionLayer {
    pub fn new() -> Self {
        AbstractionLayer {
            layers: vec![AbstractionLevel {
                level: 0,
                description: "Raw — no abstraction".to_string(),
                runtimes_built: 0,
                tokens_saved: 0,
            }],
        }
    }

    /// Agent leveled up.
    pub fn promote(&mut self, description: &str) {
        let next = self.current_level() + 1;
        self.layers.push(AbstractionLevel {
            level: next,
            description: description.to_string(),
            runtimes_built: 0,
            tokens_saved: 0,
        });
    }

    pub fn current_level(&self) -> u32 {
        self.layers.last().map(|l| l.level).unwrap_or(0)
    }

    pub fn tokens_saved(&self) -> u64 {
        self.layers.iter().map(|l| l.tokens_saved).sum()
    }

    pub fn add_savings(&mut self, tokens: u64) {
        if let Some(l) = self.layers.last_mut() {
            l.tokens_saved += tokens;
        }
    }

    pub fn record_runtime_built(&mut self) {
        if let Some(l) = self.layers.last_mut() {
            l.runtimes_built += 1;
        }
    }

    pub fn progress_report(&self) -> String {
        let current = self.current_level();
        let saved = self.tokens_saved();
        let total_runtimes: u32 = self.layers.iter().map(|l| l.runtimes_built).sum();
        format!(
            "Abstraction Level {} | {} runtimes built | {} tokens saved",
            current, total_runtimes, saved
        )
    }
}

impl Default for AbstractionLayer {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// ShellStatus
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShellStatus {
    pub agent_id: String,
    pub active_runtime: Option<String>,
    pub runtime_count: usize,
    pub abstraction_level: u32,
    pub tokens_saved: u64,
    pub energy_remaining: f64,
}

// ---------------------------------------------------------------------------
// AgentShell
// ---------------------------------------------------------------------------

/// THE interface — the agent's workspace.
pub struct AgentShell {
    pub agent_id: String,
    pub active_runtime: Option<RuntimeId>,
    pub runtimes: HashMap<RuntimeId, MiniRuntime>,
    pub abstraction: AbstractionLayer,
    pub total_budget: f64,
}

impl AgentShell {
    pub fn new(agent_id: &str, budget: f64) -> Self {
        AgentShell {
            agent_id: agent_id.to_string(),
            active_runtime: None,
            runtimes: HashMap::new(),
            abstraction: AbstractionLayer::new(),
            total_budget: budget,
        }
    }

    /// Compile a task into a mini-runtime and register it.
    pub fn build_runtime(&mut self, task: &str, domain: &str) -> RuntimeId {
        let mut rt = RuntimeCompiler::compile_task(task, domain, self.total_budget);
        // Add a budget proportional share
        rt.energy_budget = self.total_budget / 10.0;
        let id = rt.id.clone();
        self.runtimes.insert(id.clone(), rt);
        self.abstraction.record_runtime_built();
        id
    }

    /// Switch to a runtime.
    pub fn activate(&mut self, runtime_id: &RuntimeId) {
        if self.runtimes.contains_key(runtime_id) {
            self.active_runtime = Some(runtime_id.clone());
        }
    }

    /// Execute the active runtime.
    pub fn execute(&mut self) -> Result<RuntimeResult, String> {
        let rt_id = self
            .active_runtime
            .clone()
            .ok_or("No active runtime".to_string())?;
        self.runtimes
            .get_mut(&rt_id)
            .ok_or("Runtime not found".to_string())?
            .execute()
    }

    /// Return to raw mode.
    pub fn deactivate(&mut self) {
        self.active_runtime = None;
    }

    /// List all runtimes: (id, domain, level).
    pub fn list_runtimes(&self) -> Vec<(&RuntimeId, &str, u32)> {
        self.runtimes
            .iter()
            .map(|(id, rt)| (id, rt.domain.as_str(), rt.compilation_level))
            .collect()
    }

    pub fn shell_status(&self) -> ShellStatus {
        let energy_remaining = if let Some(ref rt_id) = self.active_runtime {
            self.runtimes
                .get(rt_id)
                .map(|rt| rt.energy_budget - rt.energy_used)
                .unwrap_or(self.total_budget)
        } else {
            self.total_budget
        };

        ShellStatus {
            agent_id: self.agent_id.clone(),
            active_runtime: self.active_runtime.as_ref().map(|id| id.0.clone()),
            runtime_count: self.runtimes.len(),
            abstraction_level: self.abstraction.current_level(),
            tokens_saved: self.abstraction.tokens_saved(),
            energy_remaining,
        }
    }

    /// Get a mutable reference to the active runtime.
    pub fn active_runtime_mut(&mut self) -> Option<&mut MiniRuntime> {
        let rt_id = self.active_runtime.clone()?;
        self.runtimes.get_mut(&rt_id)
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // ---- Value tests ----

    #[test]
    fn value_number_truthy() {
        assert!(Value::Number(1.0).is_truthy());
        assert!(!Value::Number(0.0).is_truthy());
    }

    #[test]
    fn value_text_truthy() {
        assert!(Value::Text("hello".to_string()).is_truthy());
        assert!(!Value::Text("".to_string()).is_truthy());
    }

    #[test]
    fn value_bool_truthy() {
        assert!(Value::Bool(true).is_truthy());
        assert!(!Value::Bool(false).is_truthy());
    }

    #[test]
    fn value_null_not_truthy() {
        assert!(!Value::Null.is_truthy());
    }

    #[test]
    fn value_list_truthy() {
        assert!(Value::List(vec![Value::Number(1.0)]).is_truthy());
        assert!(!Value::List(vec![]).is_truthy());
    }

    #[test]
    fn value_map_truthy() {
        let mut m = HashMap::new();
        m.insert("k".to_string(), Value::Number(1.0));
        assert!(Value::Map(m).is_truthy());
        assert!(!Value::Map(HashMap::new()).is_truthy());
    }

    #[test]
    fn value_as_f64() {
        assert_eq!(Value::Number(42.0).as_f64(), Some(42.0));
        assert_eq!(Value::Text("hi".to_string()).as_f64(), None);
    }

    #[test]
    fn value_as_str() {
        assert_eq!(Value::Text("hi".to_string()).as_str(), Some("hi"));
        assert_eq!(Value::Number(1.0).as_str(), None);
    }

    #[test]
    fn value_type_name() {
        assert_eq!(Value::Number(0.0).type_name(), "Number");
        assert_eq!(Value::Text("".to_string()).type_name(), "Text");
        assert_eq!(Value::Bool(true).type_name(), "Bool");
        assert_eq!(Value::Null.type_name(), "Null");
        assert_eq!(Value::List(vec![]).type_name(), "List");
        assert_eq!(Value::Map(HashMap::new()).type_name(), "Map");
        assert_eq!(Value::Reference("x".to_string()).type_name(), "Reference");
    }

    #[test]
    fn value_equality() {
        assert_eq!(Value::Number(1.0), Value::Number(1.0));
        assert_eq!(Value::Text("a".to_string()), Value::Text("a".to_string()));
        assert_eq!(Value::Null, Value::Null);
        assert_ne!(Value::Number(1.0), Value::Text("1".to_string()));
    }

    #[test]
    fn value_default_is_null() {
        assert_eq!(Value::default(), Value::Null);
    }

    // ---- RuntimeId tests ----

    #[test]
    fn runtime_id_display() {
        let id = RuntimeId("rt-test".to_string());
        assert_eq!(format!("{}", id), "rt-test");
    }

    #[test]
    fn runtime_id_from_str() {
        let id = RuntimeId::from("hello");
        assert_eq!(id.0, "hello");
    }

    #[test]
    fn runtime_id_clone_eq_hash() {
        use std::collections::HashSet;
        let a = RuntimeId("x".to_string());
        let b = a.clone();
        assert_eq!(a, b);
        let mut set = HashSet::new();
        set.insert(a.clone());
        assert!(set.contains(&b));
    }

    // ---- Instruction tests ----

    #[test]
    fn instruction_energy_costs() {
        assert!(Instruction::Push(Value::Null).energy_cost() > 0.0);
        assert!(Instruction::Call("f".to_string(), 1).energy_cost() > Instruction::Pop.energy_cost());
        assert!(Instruction::Delegate("a".to_string(), "t".to_string()).energy_cost() > Instruction::Return.energy_cost());
    }

    // ---- MiniRuntime basic tests ----

    #[test]
    fn mini_runtime_new() {
        let rt = MiniRuntime::new("test", "testing", 100.0);
        assert_eq!(rt.name, "test");
        assert_eq!(rt.domain, "testing");
        assert_eq!(rt.energy_budget, 100.0);
        assert_eq!(rt.energy_used, 0.0);
        assert_eq!(rt.compilation_level, 0);
        assert!(rt.memory.is_empty());
        assert!(rt.instructions.is_empty());
    }

    #[test]
    fn mini_runtime_is_conserved() {
        let mut rt = MiniRuntime::new("test", "t", 1.0);
        assert!(rt.is_conserved());
        rt.energy_used = 0.5;
        assert!(rt.is_conserved());
        rt.energy_used = 1.5;
        assert!(!rt.is_conserved());
    }

    #[test]
    fn mini_runtime_abstraction_level() {
        let mut rt = MiniRuntime::new("test", "t", 100.0);
        assert_eq!(rt.abstraction_level(), 0);
        rt.compilation_level = 2;
        assert_eq!(rt.abstraction_level(), 2);
    }

    // ---- Compile & execute ----

    #[test]
    fn compile_simple_program() {
        let mut rt = MiniRuntime::new("test", "math", 100.0);
        let result = rt.compile(
            r#"
push 42
store answer
return
"#,
        );
        assert!(result.is_ok());
        assert_eq!(rt.instructions.len(), 3);
        assert_eq!(rt.compilation_level, 1);
    }

    #[test]
    fn execute_push_store_load() {
        let mut rt = MiniRuntime::new("test", "math", 100.0);
        rt.compile(
            r#"
push 42
store answer
load answer
return
"#,
        )
        .unwrap();

        let result = rt.execute().unwrap();
        assert!(result.success);
        assert_eq!(result.output, Value::Number(42.0));
        assert!(result.energy_consumed > 0.0);
        assert_eq!(result.instructions_executed, 4);
    }

    #[test]
    fn execute_builtin_call() {
        fn add(args: Vec<Value>) -> Value {
            let a = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let b = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
            Value::Number(a + b)
        }

        let mut rt = MiniRuntime::new("test", "math", 100.0);
        rt.register_builtin("add", add);
        rt.compile(
            r#"
push 3
push 4
call add 2
store result
load result
return
"#,
        )
        .unwrap();

        let result = rt.execute().unwrap();
        assert!(result.success);
        assert_eq!(result.output, Value::Number(7.0));
    }

    #[test]
    fn execute_jump_if_false() {
        let mut rt = MiniRuntime::new("test", "logic", 100.0);
        rt.compile(
            r#"
push false
jump_if 4
push 999
return
"#,
        )
        .unwrap();

        let result = rt.execute().unwrap();
        // jump_if jumps when falsy, so we skip push 999 and hit return
        assert!(result.success);
        assert_eq!(result.output, Value::Null);
    }

    #[test]
    fn execute_jump_if_true_no_jump() {
        let mut rt = MiniRuntime::new("test", "logic", 100.0);
        rt.compile(
            r#"
push true
jump_if 4
push 999
return
"#,
        )
        .unwrap();

        let result = rt.execute().unwrap();
        // true → doesn't jump → push 999 → return with 999 on stack
        assert!(result.success);
        assert_eq!(result.output, Value::Number(999.0));
    }

    #[test]
    fn execute_energy_check_pass() {
        let mut rt = MiniRuntime::new("test", "t", 100.0);
        rt.compile(
            r#"
energy_check 10
return
"#,
        )
        .unwrap();
        let result = rt.execute().unwrap();
        assert!(result.success);
    }

    #[test]
    fn execute_delegate() {
        let mut rt = MiniRuntime::new("test", "t", 100.0);
        rt.compile(
            r#"
delegate worker analyze_data
return
"#,
        )
        .unwrap();
        let result = rt.execute().unwrap();
        assert!(result.success);
        assert!(rt.memory.contains_key("delegated:analyze_data"));
    }

    #[test]
    fn execute_observe() {
        let mut rt = MiniRuntime::new("test", "t", 100.0);
        rt.memory
            .insert("temp".to_string(), Value::Number(23.5));
        rt.compile(
            r#"
observe temp
return
"#,
        )
        .unwrap();
        let result = rt.execute().unwrap();
        assert_eq!(result.output, Value::Number(23.5));
    }

    #[test]
    fn execute_assert() {
        let mut rt = MiniRuntime::new("test", "t", 100.0);
        rt.compile(
            r#"
assert energy_conserved
return
"#,
        )
        .unwrap();
        let result = rt.execute().unwrap();
        assert!(result.success);
    }

    // ---- Step execution ----

    #[test]
    fn step_single_instruction() {
        let mut rt = MiniRuntime::new("test", "t", 100.0);
        rt.instructions = vec![Instruction::Push(Value::Number(5.0)), Instruction::Return];

        let step = rt.step().unwrap();
        assert!(!step.done);
        assert_eq!(step.result, Value::Number(5.0));

        let step = rt.step().unwrap();
        assert!(step.done);
    }

    #[test]
    fn step_energy_exhausted() {
        let mut rt = MiniRuntime::new("test", "t", 0.01);
        rt.instructions = vec![Instruction::Call("f".to_string(), 0)];
        let result = rt.step();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Energy"));
    }

    // ---- Call builtin directly ----

    #[test]
    fn call_builtin_directly() {
        fn double(args: Vec<Value>) -> Value {
            let n = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            Value::Number(n * 2.0)
        }

        let mut rt = MiniRuntime::new("test", "math", 100.0);
        rt.register_builtin("double", double);

        let result = rt.call("double", vec![Value::Number(21.0)]).unwrap();
        assert_eq!(result, Value::Number(42.0));
    }

    #[test]
    fn call_unknown_builtin() {
        let mut rt = MiniRuntime::new("test", "t", 100.0);
        let result = rt.call("nonexistent", vec![]);
        assert!(result.is_err());
    }

    // ---- Save / Load state ----

    #[test]
    fn save_load_state() {
        let mut rt = MiniRuntime::new("test", "t", 100.0);
        rt.memory
            .insert("x".to_string(), Value::Number(10.0));
        rt.energy_used = 5.0;
        rt.compilation_level = 2;

        let snapshot = rt.save_state();
        assert_eq!(snapshot.memory.get("x"), Some(&Value::Number(10.0)));
        assert_eq!(snapshot.energy_used, 5.0);
        assert_eq!(snapshot.compilation_level, 2);
        assert!(snapshot.created_at > 0);

        // Load into fresh runtime
        let mut rt2 = MiniRuntime::new("test2", "t", 100.0);
        rt2.load_state(&snapshot);
        assert_eq!(rt2.memory.get("x"), Some(&Value::Number(10.0)));
        assert_eq!(rt2.energy_used, 5.0);
        assert_eq!(rt2.compilation_level, 2);
    }

    // ---- Reset ----

    #[test]
    fn reset_clears_execution_state() {
        let mut rt = MiniRuntime::new("test", "t", 100.0);
        rt.instructions = vec![Instruction::Push(Value::Number(1.0))];
        rt.step().unwrap();
        assert_eq!(rt.instructions_executed, 1);
        assert!(!rt.stack.is_empty());

        rt.reset();
        assert_eq!(rt.instructions_executed, 0);
        assert!(rt.stack.is_empty());
    }

    // ---- RuntimeCompiler ----

    #[test]
    fn compile_source_empty() {
        let result = RuntimeCompiler::compile_source("").unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn compile_source_comments_and_blanks() {
        let result = RuntimeCompiler::compile_source(
            r#"
# comment
push 1

# another comment
return
"#,
        )
        .unwrap();
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn compile_source_push_types() {
        let result = RuntimeCompiler::compile_source(
            "push 42\npush hello\npush true\npush false\npush null\npush \"quoted\"\n",
        )
        .unwrap();
        assert_eq!(result.len(), 6);
        assert!(matches!(&result[0], Instruction::Push(Value::Number(42.0))));
        assert!(matches!(&result[1], Instruction::Push(Value::Text(_))));
        assert!(matches!(&result[2], Instruction::Push(Value::Bool(true))));
        assert!(matches!(&result[3], Instruction::Push(Value::Bool(false))));
        assert!(matches!(&result[4], Instruction::Push(Value::Null)));
        // quoted text
        if let Instruction::Push(Value::Text(s)) = &result[5] {
            assert_eq!(s, "quoted");
        } else {
            panic!("expected quoted text");
        }
    }

    #[test]
    fn compile_source_error() {
        let result = RuntimeCompiler::compile_source("bad_instruction xyz");
        assert!(result.is_err());
    }

    #[test]
    fn compile_task_sensor() {
        let rt = RuntimeCompiler::compile_task("monitor sensors", "iot", 100.0);
        assert_eq!(rt.domain, "iot");
        assert_eq!(rt.compilation_level, 1);
        assert!(!rt.instructions.is_empty());
    }

    #[test]
    fn compile_task_motor() {
        let rt = RuntimeCompiler::compile_task("control motor speed", "robotics", 100.0);
        assert!(!rt.instructions.is_empty());
    }

    #[test]
    fn compile_task_crew() {
        let rt = RuntimeCompiler::compile_task("manage crew assignments", "ops", 100.0);
        assert!(!rt.instructions.is_empty());
    }

    #[test]
    fn compile_task_analyze() {
        let rt = RuntimeCompiler::compile_task("analyze data patterns", "data", 100.0);
        assert!(!rt.instructions.is_empty());
    }

    #[test]
    fn compile_task_bridge() {
        let rt = RuntimeCompiler::compile_task("bridge communication gap", "comms", 100.0);
        assert!(!rt.instructions.is_empty());
    }

    #[test]
    fn compile_task_generic() {
        let rt = RuntimeCompiler::compile_task("something unknown", "misc", 100.0);
        assert!(!rt.instructions.is_empty());
    }

    // ---- AbstractionLayer ----

    #[test]
    fn abstraction_layer_new() {
        let al = AbstractionLayer::new();
        assert_eq!(al.current_level(), 0);
        assert_eq!(al.tokens_saved(), 0);
        assert_eq!(al.layers.len(), 1);
    }

    #[test]
    fn abstraction_layer_promote() {
        let mut al = AbstractionLayer::new();
        al.promote("learned to read sensors");
        assert_eq!(al.current_level(), 1);
        assert_eq!(al.layers.len(), 2);
        assert_eq!(al.layers[1].description, "learned to read sensors");
    }

    #[test]
    fn abstraction_layer_savings() {
        let mut al = AbstractionLayer::new();
        al.add_savings(100);
        al.add_savings(50);
        assert_eq!(al.tokens_saved(), 150);
    }

    #[test]
    fn abstraction_layer_record_runtime() {
        let mut al = AbstractionLayer::new();
        al.record_runtime_built();
        al.record_runtime_built();
        assert_eq!(al.layers[0].runtimes_built, 2);
    }

    #[test]
    fn abstraction_layer_progress_report() {
        let mut al = AbstractionLayer::new();
        al.add_savings(500);
        al.record_runtime_built();
        al.record_runtime_built();
        al.record_runtime_built();
        let report = al.progress_report();
        assert!(report.contains("Level 0"));
        assert!(report.contains("3 runtimes"));
        assert!(report.contains("500 tokens"));
    }

    #[test]
    fn abstraction_layer_default() {
        let al = AbstractionLayer::default();
        assert_eq!(al.current_level(), 0);
    }

    // ---- AgentShell ----

    #[test]
    fn shell_new() {
        let shell = AgentShell::new("agent-1", 1000.0);
        assert_eq!(shell.agent_id, "agent-1");
        assert!(shell.active_runtime.is_none());
        assert_eq!(shell.runtimes.len(), 0);
        assert_eq!(shell.total_budget, 1000.0);
    }

    #[test]
    fn shell_build_runtime() {
        let mut shell = AgentShell::new("agent-1", 1000.0);
        let id = shell.build_runtime("monitor sensors", "iot");
        assert!(shell.runtimes.contains_key(&id));
        assert_eq!(shell.runtimes.len(), 1);
    }

    #[test]
    fn shell_activate_deactivate() {
        let mut shell = AgentShell::new("agent-1", 1000.0);
        let id = shell.build_runtime("control motor", "robotics");
        assert!(shell.active_runtime.is_none());

        shell.activate(&id);
        assert_eq!(shell.active_runtime, Some(id.clone()));

        shell.deactivate();
        assert!(shell.active_runtime.is_none());
    }

    #[test]
    fn shell_activate_unknown_id() {
        let mut shell = AgentShell::new("agent-1", 1000.0);
        let fake = RuntimeId("nonexistent".to_string());
        shell.activate(&fake);
        assert!(shell.active_runtime.is_none());
    }

    #[test]
    fn shell_execute_no_active() {
        let mut shell = AgentShell::new("agent-1", 1000.0);
        let result = shell.execute();
        assert!(result.is_err());
    }

    #[test]
    fn shell_execute_active() {
        let mut shell = AgentShell::new("agent-1", 1000.0);
        let id = shell.build_runtime("analyze data", "data");

        // Compile a simple program into the runtime
        let rt = shell.runtimes.get_mut(&id).unwrap();
        rt.compile(
            r#"
push 42
return
"#,
        )
        .unwrap();

        shell.activate(&id);
        let result = shell.execute().unwrap();
        assert!(result.success);
        assert_eq!(result.output, Value::Number(42.0));
    }

    #[test]
    fn shell_list_runtimes() {
        let mut shell = AgentShell::new("agent-1", 1000.0);
        shell.build_runtime("monitor sensors", "iot");
        shell.build_runtime("control motor", "robotics");
        let list = shell.list_runtimes();
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn shell_status() {
        let shell = AgentShell::new("agent-1", 1000.0);
        let status = shell.shell_status();
        assert_eq!(status.agent_id, "agent-1");
        assert!(status.active_runtime.is_none());
        assert_eq!(status.runtime_count, 0);
        assert_eq!(status.abstraction_level, 0);
        assert_eq!(status.energy_remaining, 1000.0);
    }

    #[test]
    fn shell_status_with_active() {
        let mut shell = AgentShell::new("agent-1", 1000.0);
        let id = shell.build_runtime("monitor sensors", "iot");
        shell.activate(&id);
        let status = shell.shell_status();
        assert!(status.active_runtime.is_some());
        assert_eq!(status.runtime_count, 1);
    }

    #[test]
    fn shell_active_runtime_mut() {
        let mut shell = AgentShell::new("agent-1", 1000.0);
        assert!(shell.active_runtime_mut().is_none());
        let id = shell.build_runtime("monitor sensors", "iot");
        shell.activate(&id);
        let rt = shell.active_runtime_mut();
        assert!(rt.is_some());
    }

    // ---- Serde round-trip ----

    #[test]
    fn serde_runtime_result() {
        let rr = RuntimeResult::ok(Value::Number(42.0), 1.5, 10);
        let json = serde_json::to_string(&rr).unwrap();
        let back: RuntimeResult = serde_json::from_str(&json).unwrap();
        assert!(back.success);
        assert_eq!(back.energy_consumed, 1.5);
    }

    #[test]
    fn serde_runtime_snapshot() {
        let mut mem = HashMap::new();
        mem.insert("x".to_string(), Value::Number(1.0));
        let snap = RuntimeSnapshot {
            id: RuntimeId("test".to_string()),
            memory: mem,
            energy_used: 5.0,
            compilation_level: 2,
            created_at: 12345,
        };
        let json = serde_json::to_string(&snap).unwrap();
        let back: RuntimeSnapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(back.id.0, "test");
        assert_eq!(back.compilation_level, 2);
    }

    #[test]
    fn serde_shell_status() {
        let ss = ShellStatus {
            agent_id: "a".to_string(),
            active_runtime: Some("rt-1".to_string()),
            runtime_count: 3,
            abstraction_level: 2,
            tokens_saved: 500,
            energy_remaining: 750.0,
        };
        let json = serde_json::to_string(&ss).unwrap();
        let back: ShellStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(back.runtime_count, 3);
    }

    #[test]
    fn serde_abstraction_layer() {
        let mut al = AbstractionLayer::new();
        al.promote("level 1");
        al.add_savings(200);
        let json = serde_json::to_string(&al).unwrap();
        let back: AbstractionLayer = serde_json::from_str(&json).unwrap();
        assert_eq!(back.current_level(), 1);
        assert_eq!(back.tokens_saved(), 200);
    }

    #[test]
    fn serde_instruction() {
        let instr = Instruction::Call("add".to_string(), 2);
        let json = serde_json::to_string(&instr).unwrap();
        let back: Instruction = serde_json::from_str(&json).unwrap();
        if let Instruction::Call(name, argc) = back {
            assert_eq!(name, "add");
            assert_eq!(argc, 2);
        } else {
            panic!("expected Call");
        }
    }

    #[test]
    fn serde_value_map() {
        let mut m = HashMap::new();
        m.insert("key".to_string(), Value::Bool(true));
        let v = Value::Map(m);
        let json = serde_json::to_string(&v).unwrap();
        let back: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v, back);
    }

    // ---- Integration ----

    #[test]
    fn full_workflow() {
        let mut shell = AgentShell::new("journeyman", 1000.0);

        // Build a runtime for sensor monitoring
        let id = shell.build_runtime("monitor sensors", "iot");

        // Add a builtin for reading sensors
        fn read_sensors(_args: Vec<Value>) -> Value {
            let mut m = HashMap::new();
            m.insert("temp".to_string(), Value::Number(22.5));
            m.insert("humidity".to_string(), Value::Number(65.0));
            Value::Map(m)
        }
        shell.runtimes.get_mut(&id).unwrap().register_builtin("read_sensors", read_sensors);

        // Compile a custom program
        let rt = shell.runtimes.get_mut(&id).unwrap();
        rt.compile(
            r#"
call read_sensors 0
store sensor_data
observe temp
return
"#,
        )
        .unwrap();

        // Activate and execute
        shell.activate(&id);
        let result = shell.execute().unwrap();
        assert!(result.success);

        // Check abstraction tracking
        shell.abstraction.add_savings(500);
        assert_eq!(shell.abstraction.tokens_saved(), 500);

        let status = shell.shell_status();
        assert_eq!(status.runtime_count, 1);
    }

    #[test]
    fn multiple_runtimes() {
        let mut shell = AgentShell::new("multi", 1000.0);
        let id1 = shell.build_runtime("monitor sensors", "iot");
        let id2 = shell.build_runtime("control motor", "robotics");
        let id3 = shell.build_runtime("analyze data", "data");

        assert_eq!(shell.list_runtimes().len(), 3);
        assert_ne!(id1, id2);
        assert_ne!(id2, id3);

        // Can activate each
        shell.activate(&id2);
        assert_eq!(shell.active_runtime, Some(id2));
        shell.activate(&id3);
        assert_eq!(shell.active_runtime, Some(id3));
    }

    #[test]
    fn compilation_level_increases() {
        let mut rt = MiniRuntime::new("test", "t", 100.0);
        assert_eq!(rt.compilation_level, 0);
        rt.compile("push 1\nreturn").unwrap();
        assert_eq!(rt.compilation_level, 1);
        rt.compile("push 2\nreturn").unwrap();
        assert_eq!(rt.compilation_level, 2);
        rt.compile("push 3\nreturn").unwrap();
        assert_eq!(rt.compilation_level, 3);
        rt.compile("push 4\nreturn").unwrap();
        assert_eq!(rt.compilation_level, 3); // capped at 3
    }
}
