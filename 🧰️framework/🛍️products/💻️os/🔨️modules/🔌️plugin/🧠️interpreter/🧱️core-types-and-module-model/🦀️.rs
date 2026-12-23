//! 🧱️ Core types and module model: the value types and values, the core error, host calls and step outcomes, the module declarations, limits and control bounds and the core module record. See [`super`].

use super::*;

//#region 🧬️CoreTypes
pub const WASM_PAGE_BYTES: usize = 65_536;

pub const CHECKPOINT_MAGIC: &[u8; 8] = b"SEMIOWCP";

pub const CHECKPOINT_VERSION: u8 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostCall {
    pub id: u64,
    pub module: String,
    pub name: String,
    pub arguments: Vec<Value>,
    pub results: Vec<ValueType>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoreStepOutcome {
    Yield { fuel_used: u64 },
    HostCall { fuel_used: u64, call: HostCall },
    Complete { fuel_used: u64, values: Vec<Value> },
    Cancelled { fuel_used: u64 },
    Fault { fuel_used: u64, error: CoreError },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepControl {
    pub cancelled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionType {
    pub parameters: Vec<ValueType>,
    pub results: Vec<ValueType>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryLimits {
    pub minimum_pages: u64,
    pub maximum_pages: Option<u64>,
    pub memory64: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableLimits {
    pub element: ValueType,
    pub minimum: u64,
    pub maximum: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Function(u32),
    Table(u32),
    Memory(u32),
    Global(u32),
}
//#endregion 🧬️CoreTypes

//#region 📦️ModuleModel
#[derive(Clone, Debug)]
pub struct CoreModule {
    pub bytes_fingerprint: u64,
    pub types: Vec<FunctionType>,
    pub functions: Vec<FunctionDecl>,
    pub tables: Vec<TableLimits>,
    pub memories: Vec<MemoryLimits>,
    pub globals: Vec<GlobalDecl>,
    pub exports: BTreeMap<String, ExportKind>,
    pub start: Option<u32>,
    pub elements: Vec<ElementDecl>,
    pub data: Vec<DataDecl>,
}

#[derive(Clone, Debug)]
pub enum FunctionDecl {
    Import { module: String, name: String, type_index: u32 },
    Defined { type_index: u32, locals: Vec<ValueType>, body: Arc<[u8]>, controls: Arc<ControlTable> },
}

impl FunctionDecl {
    pub fn type_index(&self) -> u32 {
        match self {
            Self::Import { type_index, .. } | Self::Defined { type_index, .. } => *type_index,
        }
    }
}

#[derive(Clone, Debug)]
pub struct GlobalDecl {
    pub value_type: ValueType,
    pub mutable: bool,
    pub initializer: ConstExpr,
}

#[derive(Clone, Debug)]
pub enum ConstExpr {
    Value(Value),
    Global(u32),
    RefFunction(u32),
}

#[derive(Clone, Debug)]
pub struct ElementDecl {
    pub mode: SegmentMode,
    pub table: u32,
    pub offset: Option<ConstExpr>,
    pub values: Vec<Option<u32>>,
}

#[derive(Clone, Debug)]
pub struct DataDecl {
    pub mode: SegmentMode,
    pub memory: u32,
    pub offset: Option<ConstExpr>,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentMode {
    Active,
    Passive,
    Declarative,
}

#[derive(Clone, Copy, Debug)]
pub struct ControlBounds {
    pub else_pc: Option<usize>,
    pub end_pc: usize,
}

/// 🗂️ Structured instruction bounds sorted by pc, found by binary search.
#[derive(Clone, Debug)]
pub struct ControlTable(Vec<(usize, ControlBounds)>);

impl ControlTable {
    pub fn get(&self, pc: &usize) -> Option<&ControlBounds> {
        self.0.binary_search_by_key(pc, |(start, _)| *start).ok().map(|index| &self.0[index].1)
    }
}

impl From<BTreeMap<usize, ControlBounds>> for ControlTable {
    fn from(controls: BTreeMap<usize, ControlBounds>) -> Self {
        Self(controls.into_iter().collect())
    }
}

impl CoreModule {
    pub fn parse(bytes: &[u8]) -> Result<Self, CoreError> {
        ModuleParser::parse(bytes)
    }

    /// 🛑️ [`Self::parse`] that stops with an error once `keep_going` answers `false`.
    pub fn parse_observed(bytes: &[u8], keep_going: &mut dyn FnMut() -> bool) -> Result<Self, CoreError> {
        ModuleParser::parse_observed(bytes, keep_going)
    }

    pub fn function_type(&self, index: u32) -> Result<&FunctionType, CoreError> {
        let declaration = self.functions.get(index as usize).ok_or_else(|| CoreError::Validation(format!("function index {index} is out of bounds")))?;
        self.types.get(declaration.type_index() as usize).ok_or_else(|| CoreError::Validation(format!("function {index} has an invalid type index")))
    }

    pub fn export(&self, name: &str) -> Option<&ExportKind> {
        self.exports.get(name)
    }

    pub fn exports(&self) -> impl Iterator<Item = (&str, &ExportKind)> {
        self.exports.iter().map(|(name, export)| (name.as_str(), export))
    }
}
//#endregion 📦️ModuleModel
