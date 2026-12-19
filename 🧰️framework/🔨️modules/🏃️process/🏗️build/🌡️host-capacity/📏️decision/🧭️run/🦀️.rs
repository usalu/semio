//! 🧭️ Prepares a literal capacity command and sizes its request before admission.

#[path = "../../../../📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🦀️.rs"]
pub mod unit_ceiling;
#[path = "../../🦀️cargo-grant/🦀️.rs"]
pub mod cargo;
#[path = "policy.rs"]
mod policy;
pub use policy::{GraphPlanSizing, Offload, Plan, Policy, Priority, Request, SizedCargo};

pub use serde_json::Value;
use std::{ffi::{OsStr, OsString}, fmt, path::{Path, PathBuf}, process::Command, sync::LazyLock};

const ROUTE: &str = include_str!("🧬️schema/🔣️.json");
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(ROUTE).expect("capacity run request contract"));

fn protocol(name: &str) -> &'static Value { &CONTRACT["definitions"]["Protocol"]["const"][name] }
fn word(name: &str) -> &'static str { protocol(name).as_str().expect("capacity run argument") }
fn number(name: &str) -> u64 { protocol(name).as_u64().expect("capacity run default") }

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    Deferred,
    Cancelled,
    NoCommand,
    Positive(&'static str),
    InteractiveMemory,
    ElasticSpeculativeMemory,
    InvalidUnit,
    UnknownOperation(String),
    UnknownClass(String),
    InvalidPolicy(String),
    InvalidRequest(String),
    InvalidPlan(String),
}

impl Error {
    /// 📜 Confirms the active checkout declares the same argument syntax and localized faults.
    pub fn contract_matches(schema:&Value)->bool{
        let definitions=&schema["definitions"];
        ["Protocol","RunFaultMessages"].iter().all(|key|definitions[*key]==CONTRACT["definitions"][*key])
    }

    /// 💬 Formats a user input fault in the explicitly selected language.
    pub fn usage_message(&self, language:&str)->Option<String>{
        let (key, value)=match self {
            Self::NoCommand=>("command", ""),
            Self::Positive(flag)=>("positive", *flag),
            Self::InteractiveMemory=>("interactive", ""),
            Self::ElasticSpeculativeMemory=>("elastic", ""),
            Self::InvalidUnit=>("unit", ""),
            Self::UnknownOperation(operation)=>("operation", operation.as_str()),
            Self::UnknownClass(class)=>("class", class.as_str()),
            _=>return None,
        };
        Some(CONTRACT["definitions"]["RunFaultMessages"]["const"][key][language].as_str()?.replace("{value}",value))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Deferred => formatter.write_str("Capacity run requires its retained request owner"),
            Self::Cancelled => formatter.write_str("Capacity unit history cancelled"),
            Self::NoCommand | Self::Positive(_) | Self::InteractiveMemory | Self::ElasticSpeculativeMemory | Self::InvalidUnit | Self::UnknownOperation(_) | Self::UnknownClass(_) =>
                formatter.write_str(&self.usage_message("en").expect("capacity request diagnostic")),
            Self::InvalidPolicy(detail) => write!(formatter, "Closed host capacity policy required: {detail}"),
            Self::InvalidRequest(detail) => write!(formatter, "Closed host capacity request required: {detail}"),
            Self::InvalidPlan(detail) => write!(formatter, "Closed host capacity plan required: {detail}"),
        }
    }
}

impl std::error::Error for Error {}

/// 🪪️ Separates ordinary gate selection from the closed exact reservation requirement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReservationMode {
    Policy,
    Exact { memory: u64, cpu: u64, requires_fresh: bool },
}

/// 🧾️ The gate input and the original physical child operands.
#[derive(Clone)]
pub struct Prepared {
    pub request: Request,
    pub reservation: ReservationMode,
    pub unit_sized:bool,
    argv: Vec<OsString>,
    cwd: PathBuf,
}

impl Prepared {
    /// 📍 Binds the scheduling metadata to the actual command prepared by the registered tool owner.
    pub fn for_tool(request:Request,command:&Command)->Result<Self,Error>{
        let cwd=command.get_current_dir().filter(|cwd|cwd.is_absolute())
            .ok_or_else(||Error::InvalidRequest("absolute tool working directory required".into()))?;
        let argv=std::iter::once(command.get_program()).chain(command.get_args()).map(OsStr::to_os_string).collect();
        Ok(Self{request,reservation:ReservationMode::Policy,unit_sized:false,argv,cwd:cwd.to_owned()})
    }
    pub fn argv(&self) -> &[OsString] { &self.argv }
    pub fn cwd(&self) -> &Path { &self.cwd }
    pub fn command(&self) -> Command {
        let mut command = Command::new(&self.argv[0]);
        command.args(&self.argv[1..]).current_dir(&self.cwd);
        command
    }
}

struct Flags<'a> {
    memory: Option<&'a str>,
    cpu: Option<&'a str>,
    jobs: Option<&'a str>,
    operation: Option<&'a str>,
    unit: Option<&'a str>,
    queued_since: Option<&'a str>,
    class: Option<&'a str>,
    pausable: bool,
    elastic: bool,
}

impl<'a> Flags<'a> {
    fn parse(head: &'a [OsString]) -> Result<Self, Error> {
        let mut out = Self { memory: None, cpu: None, jobs: None, operation: None, unit: None, queued_since: None, class: None, pausable: false, elastic: false };
        let mut words = head.iter();
        while let Some(argument) = words.next() {
            let argument = argument.to_str().ok_or(Error::Deferred)?;
            let (flag, inline) = argument.split_once('=').map_or((argument, None), |(key, value)| (key, Some(value)));
            if argument == word("pausable") { out.pausable = true; continue; }
            if argument == word("elastic") { out.elastic = true; continue; }
            let destination = if flag == word("memory") { &mut out.memory }
                else if flag == word("cpu") { &mut out.cpu }
                else if flag == word("jobs") { &mut out.jobs }
                else if flag == word("unit") { &mut out.unit }
                else if flag == word("operation") { &mut out.operation }
                else if flag == word("queuedSince") { &mut out.queued_since }
                else if flag == word("class") { &mut out.class }
                else { return Err(Error::Deferred); };
            let value = inline.or_else(|| words.next()?.to_str().filter(|value| !value.starts_with("--"))).ok_or(Error::Deferred)?;
            destination.get_or_insert(value);
        }
        Ok(out)
    }
}

fn positive(value: Option<&str>, flag: &'static str) -> Result<Option<u64>, Error> {
    let Some(value) = value else { return Ok(None); };
    let value = value.trim_matches(|c: char| (c.is_whitespace() && c != '\u{0085}') || c == '\u{feff}');
    let maximum = number("maximumSafeInteger") as f64;
    let radix = match value.as_bytes().get(..2) {
        Some(b"0x" | b"0X") => Some(16),
        Some(b"0o" | b"0O") => Some(8),
        Some(b"0b" | b"0B") => Some(2),
        _ => None,
    };
    let parsed = if let Some(radix) = radix {
        let digits = &value[2..];
        if digits.starts_with('+') { None } else { u64::from_str_radix(digits, radix).ok().map(|value| value as f64) }
    } else { value.parse::<f64>().ok() };
    parsed.filter(|value| *value >= 1.0 && *value <= maximum && value.fract() == 0.0)
        .map(|value| Some(value as u64)).ok_or(Error::Positive(flag))
}

/// 🎯 Selects an explicit reservation whose scheduler estimate needs no history or measured unit.
pub fn explicit_memory(flags:&[OsString])->Option<u64>{
    let flags=Flags::parse(flags).ok()?;
    if flags.unit.is_some(){return None;}
    positive(flags.memory,word("memory")).ok()?
}

/// 📏️ Builds the normal gate request from arguments after the public capacity run verb.
pub fn prepare(args: &[OsString], cwd: &Path, id: &str, environment_priority: Option<&OsStr>, policy: &Policy) -> Result<Prepared, Error> {
    prepare_with_unit_peak(args,cwd,id,environment_priority,policy,&|_|Ok(None))
}

/// 🔎️ Observes one optional, trusted compiler ledger only for a valid literal unit request.
pub fn prepare_with_unit_peak(
    args:&[OsString],cwd:&Path,id:&str,environment_priority:Option<&OsStr>,policy:&Policy,
    observe:&dyn Fn(&str)->Result<Option<u64>,Error>,
)->Result<Prepared,Error>{
    RunArguments::parse(args)?.prepare(cwd,id,environment_priority,policy,observe)
}

/// ⌨️ A checked command line whose child operands retain their operating-system encoding.
pub struct RunArguments<'a> {
    argv: &'a [OsString],
    operation: &'a str,
    asked: Option<u64>,
    cpu: u64,
    jobs: u64,
    unit: Option<(&'a str,u64)>,
    queued_since: Option<u64>,
    class: Option<Priority>,
    pausable: bool,
    elastic: bool,
}

impl<'a> RunArguments<'a> {
    /// 🔤 Resolves command syntax without constructing an admission policy or opening telemetry.
    pub fn parse(args: &'a [OsString]) -> Result<Self, Error> {
        let split=args.iter().position(|arg|arg==word("boundary")).ok_or(Error::NoCommand)?;
        let argv=args.get(split+1..).filter(|tail|!tail.is_empty()).ok_or(Error::NoCommand)?;
        let flags=Flags::parse(&args[..split])?;
        let unit=flags.unit.map(|spec|unit_ceiling::grant(spec).map(|floor|(spec,floor)).ok_or(Error::InvalidUnit)).transpose()?;
        let asked=positive(flags.memory,word("memory"))?;
        let cpu=positive(flags.cpu,word("cpu"))?.unwrap_or_else(||number("defaultCpu"));
        let jobs=positive(flags.jobs,word("jobs"))?.unwrap_or_else(||number("defaultJobs"));
        let queued_since=positive(flags.queued_since,word("queuedSince"))?;
        if queued_since.is_some_and(|since|std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(false,|now|u128::from(since)>now.as_millis())){return Err(Error::Positive(word("queuedSince")));}
        let class=flags.class.map(|name|Priority::named(name).ok_or_else(||Error::UnknownClass(name.into()))).transpose()?;
        let operation=flags.operation.unwrap_or_else(||word("defaultOperation"));
        if operation==word("interactiveService") && asked.is_none(){return Err(Error::InteractiveMemory);}
        if flags.elastic&&(class!=Some(Priority::Speculative)||operation!=word("defaultOperation")||asked.is_none()||unit.is_some()){
            return Err(Error::ElasticSpeculativeMemory);
        }
        Ok(Self{argv,operation,asked,cpu,jobs,unit,queued_since,class,pausable:flags.pausable,elastic:flags.elastic})
    }

    /// 🧮 Sizes the parsed request with the selected policy and any observed compiler peak.
    pub fn prepare(self,cwd:&Path,id:&str,environment_priority:Option<&OsStr>,policy:&Policy,
        observe:&dyn Fn(&str)->Result<Option<u64>,Error>,
    )->Result<Prepared,Error>{
        let unit=self.unit.map(|(spec,declared)|{
            let learned=observe(spec)?.and_then(unit_ceiling::growth).unwrap_or_default();
            Ok(declared.max(learned))
        }).transpose()?;
        let priority=self.class.or_else(||Priority::from_environment(environment_priority));
        let (request,reservation)=match self.asked.max(unit){
            Some(memory)=>{
                let service=self.operation==word("interactiveService");
                let operation=if service{self.operation}else{word("defaultOperation")};
                let priority=if service{Priority::Interactive}else{priority.unwrap_or(Priority::Batch)};
                (Request::exact(id,operation,priority,memory,self.cpu),ReservationMode::Exact{memory,cpu:self.cpu,requires_fresh:service})
            }
            None=>(policy.request(id,self.operation,priority,self.jobs)?,ReservationMode::Policy),
        };
        let request=request.queued_since(self.queued_since).pausable(self.pausable).elastic(self.elastic);
        request.verify()?;
        Ok(Prepared{request,reservation,unit_sized:unit.is_some(),argv:self.argv.to_vec(),cwd:cwd.to_owned()})
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
