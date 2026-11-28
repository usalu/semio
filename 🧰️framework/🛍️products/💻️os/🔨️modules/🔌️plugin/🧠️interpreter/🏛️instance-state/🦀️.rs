//! 🏛️ Instance state: the core instance, its memory, table and global state, the machine, frames and control frames and the instance construction and call entry. See [`super`].

use super::*;

//#region 🏗️InstanceState
#[derive(Clone, Debug)]
pub struct CoreInstance {
    pub module: Arc<CoreModule>,
    pub memories: Vec<MemoryState>,
    pub tables: Vec<TableState>,
    pub globals: Vec<GlobalState>,
    pub data: Vec<Option<Vec<u8>>>,
    pub elements: Vec<Option<Vec<Option<u32>>>>,
    pub machine: Option<Machine>,
    pub pool: FramePool,
    pub next_host_call: u64,
    pub preparation_storage: Option<usize>,
}

/// 🏊️ Size classes of pooled vectors: capacities 1, 2, 4, ... 1024 elements.
pub const POOL_CLASSES: usize = 11;
/// 🏊️ Declared bound of pooled vectors per kind and class, the call-depth bound of the pool.
pub const POOL_LIMIT: usize = 1024;

/// 🏊️ Instance-owned empty frame vectors per kind and size class, reused last-in first-out; a stack's backing grows only through a paid step.
#[derive(Clone, Debug, Default)]
pub struct FramePool {
    pub locals: [Vec<Vec<Value>>; POOL_CLASSES],
    pub controls: [Vec<Vec<ControlFrame>>; POOL_CLASSES],
    pub types: [Vec<Vec<ValueType>>; POOL_CLASSES],
}

#[derive(Clone, Debug)]
pub struct MemoryState {
    pub bytes: Vec<u8>,
    pub maximum_pages: Option<u64>,
    pub memory64: bool,
}

#[derive(Clone, Debug)]
pub struct TableState {
    pub values: Vec<Option<u64>>,
    pub element: ValueType,
    pub maximum: Option<u64>,
}

#[derive(Clone, Copy, Debug)]
pub struct GlobalState {
    pub value: Value,
    pub mutable: bool,
}

#[derive(Clone, Debug)]
pub struct Machine {
    pub values: Vec<Value>,
    pub frames: Vec<Frame>,
    pub pending_host: Option<PendingHost>,
}

#[derive(Clone, Debug)]
pub struct PendingHost {
    pub call: HostCall,
    pub stack_height: usize,
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub function: u32,
    pub pc: usize,
    pub locals: Vec<Value>,
    pub stack_base: usize,
    pub controls: Vec<ControlFrame>,
}

#[derive(Clone, Debug)]
pub struct ControlFrame {
    pub kind: ControlKind,
    pub start_pc: usize,
    pub end_pc: usize,
    pub stack_height: usize,
    pub branch_types: Vec<ValueType>,
    pub result_types: Vec<ValueType>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    Function,
    Block,
    Loop,
    If,
}

impl CoreModule{
    pub fn original_start_function(&self)->Option<u32>{self.start}
}

impl CoreInstance {
    pub fn instantiate(module: Arc<CoreModule>) -> Result<Self, CoreError> {
        Self::instantiate_with_storage(module, None)
    }

    pub fn instantiate_preparing(module: Arc<CoreModule>, storage: usize) -> Result<Self, CoreError> {
        let remaining = remaining_preparation_storage(&module, storage)
            .ok_or_else(|| CoreError::State("actor preparation initial storage exceeds its budget".into()))?;
        Self::instantiate_with_storage(module, Some(remaining))
    }

    fn instantiate_with_storage(module: Arc<CoreModule>, preparation_storage: Option<usize>) -> Result<Self, CoreError> {
        let mut instance = Self {
            memories: module
                .memories
                .iter()
                .map(|limits| {
                    let length = pages_to_bytes(limits.minimum_pages)?;
                    Ok(MemoryState { bytes: vec![0; length], maximum_pages: limits.maximum_pages, memory64: limits.memory64 })
                })
                .collect::<Result<Vec<_>, CoreError>>()?,
            tables: module
                .tables
                .iter()
                .map(|limits| {
                    let length = usize::try_from(limits.minimum).map_err(|_| CoreError::Validation("table minimum exceeds host usize".into()))?;
                    Ok(TableState { values: vec![None; length], element: limits.element, maximum: limits.maximum })
                })
                .collect::<Result<Vec<_>, CoreError>>()?,
            globals: Vec::with_capacity(module.globals.len()),
            data: module.data.iter().map(|segment| Some(segment.bytes.clone())).collect(),
            elements: module.elements.iter().map(|segment| Some(segment.values.clone())).collect(),
            module,
            machine: None,
            pool: FramePool::default(),
            next_host_call: 1,
            preparation_storage,
        };
        for declaration in &instance.module.globals {
            let value = instance.evaluate_const(&declaration.initializer)?;
            expect_type(value, declaration.value_type)?;
            instance.globals.push(GlobalState { value, mutable: declaration.mutable });
        }
        instance.initialize_segments()?;
        if let Some(start) = instance.module.start {
            instance.begin_function(start, Vec::new())?;
        }
        Ok(instance)
    }

    pub fn begin_export(&mut self, name: &str, arguments: Vec<Value>) -> Result<(), CoreError> {
        if self.machine.is_some() {
            return Err(CoreError::State("an invocation is already active".into()));
        }
        let function = match self.module.exports.get(name) {
            Some(ExportKind::Function(function)) => *function,
            Some(_) => return Err(CoreError::State(format!("export {name} is not a function"))),
            None => return Err(CoreError::State(format!("function export {name} does not exist"))),
        };
        self.begin_function(function, arguments)
    }

    pub fn begin_function(&mut self, function: u32, arguments: Vec<Value>) -> Result<(), CoreError> {
        if self.machine.is_some() {
            return Err(CoreError::State("an invocation is already active".into()));
        }
        self.machine = Some(Machine { values: Vec::new(), frames: Vec::new(), pending_host: None });
        if let Err(error) = self.enter_function(function, arguments) {
            self.machine = None;
            return Err(error);
        }
        Ok(())
    }

    pub fn active(&self) -> bool {
        self.machine.is_some()
    }

    pub fn pending_host_call(&self) -> Option<&HostCall> {
        self.machine.as_ref()?.pending_host.as_ref().map(|pending| &pending.call)
    }

    /// 🎲 Stores the fixed `wasi:random/insecure-seed` preparation bytes.
    pub(crate) fn write_preparation_seed(&mut self, address: i32) -> Result<(), CoreError> {
        let bytes = &mut self.memories[0].bytes;
        let start = usize::try_from(address).map_err(|_| CoreError::State("bad seed".into()))?;
        let end = start.checked_add(16).ok_or_else(|| CoreError::State("bad seed".into()))?;
        bytes.get_mut(start..end).ok_or_else(|| CoreError::State("bad seed".into()))?.copy_from_slice(b"semio-prepare-se");
        Ok(())
    }

    pub fn resume_host(&mut self, call_id: u64, result: Result<Vec<Value>, String>) -> Result<(), CoreError> {
        let machine = self.machine.as_mut().ok_or_else(|| CoreError::State("no invocation is active".into()))?;
        let pending = machine.pending_host.take().ok_or_else(|| CoreError::State("no host call is pending".into()))?;
        if pending.call.id != call_id {
            machine.pending_host = Some(pending);
            return Err(CoreError::State(format!("host reply {call_id} does not match pending call")));
        }
        let values = result.map_err(CoreError::Host)?;
        check_values(&values, &pending.call.results)?;
        machine.values.truncate(pending.stack_height);
        machine.values.extend(values);
        Ok(())
    }

    pub fn step(&mut self, fuel: u64, control: StepControl) -> CoreStepOutcome {
        let mut used = 0u64;
        if self.machine.is_none() {
            return CoreStepOutcome::Fault { fuel_used: used, error: CoreError::State("no invocation is active".into()) };
        }
        if let Some(call) = self.pending_host_call().cloned() {
            return CoreStepOutcome::HostCall { fuel_used: used, call };
        }
        let Some(mut machine) = self.machine.take() else { return CoreStepOutcome::Fault { fuel_used: used, error: CoreError::State("no invocation is active".into()) } };
        let module = Arc::clone(&self.module);
        while used < fuel {
            if control.cancelled {
                return CoreStepOutcome::Cancelled { fuel_used: used };
            }
            match self.execute_machine(&module, &mut machine) {
                Ok(InstructionProgress::Continue) => used += 1,
                Ok(InstructionProgress::Host(call)) => {
                    used += 1;
                    self.machine = Some(machine);
                    return CoreStepOutcome::HostCall { fuel_used: used, call };
                }
                Ok(InstructionProgress::Complete(values)) => {
                    used += 1;
                    return CoreStepOutcome::Complete { fuel_used: used, values };
                }
                Err(error) => {
                    used += 1;
                    self.machine = Some(machine);
                    let error = self.diagnose_fault(error);
                    self.machine = None;
                    return CoreStepOutcome::Fault { fuel_used: used, error };
                }
            }
        }
        self.machine = Some(machine);
        CoreStepOutcome::Yield { fuel_used: used }
    }

    fn diagnose_fault(&self, error: CoreError) -> CoreError {
        let CoreError::Trap(message) = &error else { return error };
        if !message.contains("is out of bounds: start=4294") {
            return error;
        }
        let Some(Value::I32(pointer)) = self.globals.first().filter(|global| global.mutable).map(|global| global.value) else { return error };
        if pointer >= 0 {
            return error;
        }
        let depth = self.machine.as_ref().map_or(0, |machine| machine.frames.len());
        CoreError::Trap(format!("{message} — the guest's shadow stack underflowed at call depth {depth} (stack pointer {pointer}); link the component with a larger `-zstack-size`"))
    }

    pub fn memory(&self, index: u32) -> Option<&[u8]> {
        self.memories.get(index as usize).map(|memory| memory.bytes.as_slice())
    }

    pub fn memory_mut(&mut self, index: u32) -> Option<&mut [u8]> {
        self.memories.get_mut(index as usize).map(|memory| memory.bytes.as_mut_slice())
    }

    fn evaluate_const(&self, expression: &ConstExpr) -> Result<Value, CoreError> {
        match expression {
            ConstExpr::Value(value) => Ok(*value),
            ConstExpr::Global(index) => self.globals.get(*index as usize).map(|global| global.value).ok_or_else(|| CoreError::Validation(format!("constant global {index} is out of bounds"))),
            ConstExpr::RefFunction(index) => Ok(Value::FuncRef(Some(*index))),
        }
    }

    fn initialize_segments(&mut self) -> Result<(), CoreError> {
        for index in 0..self.module.data.len() {
            let declaration = &self.module.data[index];
            if declaration.mode != SegmentMode::Active {
                continue;
            }
            let offset = self.evaluate_const(declaration.offset.as_ref().ok_or_else(|| CoreError::Validation("active data segment has no offset".into()))?)?.as_i32()? as u32 as usize;
            let memory = self.memories.get_mut(declaration.memory as usize).ok_or_else(|| CoreError::Validation(format!("data memory {} is out of bounds", declaration.memory)))?;
            let end = checked_end(offset, declaration.bytes.len(), memory.bytes.len(), "active data segment")?;
            memory.bytes[offset..end].copy_from_slice(&declaration.bytes);
            self.data[index] = None;
        }
        for index in 0..self.module.elements.len() {
            let declaration = &self.module.elements[index];
            if declaration.mode == SegmentMode::Declarative {
                self.elements[index] = None;
                continue;
            }
            if declaration.mode != SegmentMode::Active {
                continue;
            }
            let offset = self.evaluate_const(declaration.offset.as_ref().ok_or_else(|| CoreError::Validation("active element segment has no offset".into()))?)?.as_i32()? as u32 as usize;
            let table = self.tables.get_mut(declaration.table as usize).ok_or_else(|| CoreError::Validation(format!("element table {} is out of bounds", declaration.table)))?;
            let end = checked_end(offset, declaration.values.len(), table.values.len(), "active element segment")?;
            for (target, source) in table.values[offset..end].iter_mut().zip(&declaration.values) {
                *target = source.map(u64::from);
            }
            self.elements[index] = None;
        }
        Ok(())
    }
}

fn remaining_preparation_storage(module: &CoreModule, mut remaining: usize) -> Option<usize> {
    let mut reserve = |count: usize, width: usize| {
        remaining = remaining.checked_sub(count.checked_mul(width)?)?;
        Some(())
    };
    for memory in &module.memories { reserve(pages_to_bytes(memory.minimum_pages).ok()?, 1)?; }
    for table in &module.tables { reserve(usize::try_from(table.minimum).ok()?, size_of::<Option<u64>>())?; }
    for segment in &module.data { reserve(segment.bytes.len(), 1)?; }
    for segment in &module.elements { reserve(segment.values.len(), size_of::<Option<u32>>())?; }
    reserve(module.globals.len(), size_of::<GlobalState>())?;
    Some(remaining)
}

#[derive(Clone, Debug)]
pub enum InstructionProgress {
    Continue,
    Host(HostCall),
    Complete(Vec<Value>),
}
//#endregion 🏗️InstanceState

#[cfg(feature = "testkit")]
impl CoreInstance {
    /// 📍️ Observes the current function index and instruction byte offset for testkit profiling.
    pub fn testkit_scalar_site(&self) -> Option<(u32, usize)> {
        let frame = self.machine.as_ref()?.frames.last()?;
        Some((frame.function, frame.pc))
    }
    /// 📍️ Observes frame count, outermost pc, operands and operand storage address to prove a refused step changed nothing.
    pub fn testkit_stack_site(&self) -> Option<(usize, usize, Vec<Value>, usize)> {
        let machine = self.machine.as_ref()?;
        Some((machine.frames.len(), machine.frames.first()?.pc, machine.values.clone(), machine.values.as_ptr() as usize))
    }
}

#[cfg(feature = "testkit")]
impl CoreInstance {
    /// 🏊️ Observes the pooled vectors per kind (locals, controls, types) and whether every pooled vector is empty.
    pub fn testkit_pool_shape(&self) -> ([usize; 3], bool) {
        let pool = &self.pool;
        let shape = [pool.locals.iter().map(Vec::len).sum(), pool.controls.iter().map(Vec::len).sum(), pool.types.iter().map(Vec::len).sum()];
        (shape, pool.locals.iter().flatten().all(Vec::is_empty) && pool.controls.iter().flatten().all(Vec::is_empty) && pool.types.iter().flatten().all(Vec::is_empty))
    }
}
