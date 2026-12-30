#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum QuantityKind {
    Dimensionless,
    Length,
    Area,
    Volume,
    Mass,
    MassPerArea,
    Time,
    Temperature,
    Force,
    Pressure,
    Stress,
    Moment,
    Energy,
    EnergyPerArea,
    PowerPerPerson,
    Power,
    FanPower,
    ThermalConductivity,
    ThermalResistance,
    HeatTransferCoefficient,
    AirPermeability,
    VentilationRate,
    Acceleration,
    Velocity,
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Quantity{pub kind:QuantityKind,pub value:f64} impl Quantity{pub fn new(kind:QuantityKind,value:f64)->Self{Self{kind,value}}}
#[derive(Clone,Debug,PartialEq,semio_framework_value::ToValue,semio_framework_value::FromValue)] pub struct LocalizedCopy{pub en:String,pub de:String} impl LocalizedCopy{pub fn new(en:impl Into<String>,de:impl Into<String>)->Self{Self{en:en.into(),de:de.into()}}}
#[derive(Clone,Debug,PartialEq)] pub struct SubjectRef{pub entity_id:String,pub path:String,pub label:LocalizedCopy} impl SubjectRef{pub fn new(e:impl Into<String>,p:impl Into<String>,label:LocalizedCopy)->Self{Self{entity_id:e.into(),path:p.into(),label}} pub fn whole(l:LocalizedCopy)->Self{Self::new("","",l)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum RemedyBound{AtLeast,AtMost,Exactly,OneOf,Remove,Insert} pub const MAX_REMEDY_WRITES:usize=64;
#[derive(Clone,Debug,PartialEq)] pub struct Remedy{pub target:SubjectRef,pub current:Quantity,pub required:Quantity,pub bound:RemedyBound,pub options:Vec<String>,pub action:LocalizedCopy,pub applicable:bool}
impl Remedy {
    pub fn at_least(target: SubjectRef, current: Quantity, required: Quantity, action: LocalizedCopy) -> Self {
        Self { target, current, required, bound: RemedyBound::AtLeast, options: Vec::new(), action, applicable: true }
    }

    pub fn at_most(target: SubjectRef, current: Quantity, required: Quantity, action: LocalizedCopy) -> Self {
        Self { target, current, required, bound: RemedyBound::AtMost, options: Vec::new(), action, applicable: true }
    }

    pub fn exactly(target: SubjectRef, current: Quantity, required: Quantity, action: LocalizedCopy) -> Self {
        Self { target, current, required, bound: RemedyBound::Exactly, options: Vec::new(), action, applicable: true }
    }

    /// ➖ Removes the list row `target.path` selects (`factorOverrides[id=x]`), for example a deviation row that resets to the annex value.
    pub fn remove(target: SubjectRef, action: LocalizedCopy) -> Self {
        Self {
            target,
            current: Quantity::new(QuantityKind::Dimensionless, 0.0),
            required: Quantity::new(QuantityKind::Dimensionless, 0.0),
            bound: RemedyBound::Remove,
            options: Vec::new(),
            action,
            applicable: true,
        }
    }

    /// ➕ Inserts a typed row at the end of the list `target.path` names (`stiffeners`): `row_json` is the row as JSON, its string value `"$required"` is replaced by `required` (the computed position or size), and the family's insert rule commits it.
    pub fn insert(target: SubjectRef, row_json: impl Into<String>, required: Quantity, action: LocalizedCopy) -> Self {
        Self { target, current: Quantity::new(required.kind, 0.0), required, bound: RemedyBound::Insert, options: vec![row_json.into()], action, applicable: true }
    }

    /// 💡 A notice without a write: it names what to change when no value of a single field can be solved (`applicable: false`, no options), so the checks window shows the text and never offers a one-click apply.
    pub fn advisory(target: SubjectRef, action: LocalizedCopy) -> Self {
        Self { applicable: false, ..Self::one_of(target, Vec::new(), action) }
    }

    pub fn one_of(target: SubjectRef, options: Vec<String>, action: LocalizedCopy) -> Self {
        Self {
            target,
            current: Quantity::new(QuantityKind::Dimensionless, 0.0),
            required: Quantity::new(QuantityKind::Dimensionless, 0.0),
            bound: RemedyBound::OneOf,
            options,
            action,
            applicable: true,
        }
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)] pub enum CheckStatus{NotApplicable,Info,Pass,Warning,UnverifiedBasis,Fail}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum AnnexChoice{En,De}
#[derive(Clone,Debug,PartialEq)] pub struct ClauseId{pub family:String,pub part:String,pub section:String} impl ClauseId{pub fn new(f:&str,p:&str,s:&str)->Self{Self{family:f.into(),part:p.into(),section:s.into()}}}
#[derive(Clone,Debug,PartialEq)] pub enum NormError{InvalidValue{field:String,reason:String},IncompleteInput{field:String}}
#[derive(Clone,Debug,PartialEq)] pub struct CheckResult{pub id:String,pub part:String,pub clause:ClauseId,pub subject:SubjectRef,pub title:LocalizedCopy,pub status:CheckStatus,pub computed:Quantity,pub limit:Quantity,pub utilization:f64,pub explanation:LocalizedCopy,pub remedies:Vec<Remedy>}
pub struct CheckBuilder(CheckResult);
fn q0()->Quantity{Quantity::new(QuantityKind::Dimensionless,0.0)} fn ratio(a:f64,b:f64)->f64{if b.abs()<f64::EPSILON{if a.abs()<f64::EPSILON{0.0}else{1e9}}else{a/b}}
impl CheckResult{pub fn assess(id:impl Into<String>,part:impl Into<String>,clause:ClauseId,subject:SubjectRef,title:LocalizedCopy)->CheckBuilder{CheckBuilder(CheckResult{id:id.into(),part:part.into(),clause,subject,title,status:CheckStatus::Pass,computed:q0(),limit:q0(),utilization:0.0,explanation:LocalizedCopy::new("",""),remedies:vec![]})}}
impl CheckBuilder{pub fn annex(self,_:AnnexChoice)->Self{self}pub fn status(mut self,s:CheckStatus)->Self{self.0.status=s;self}pub fn explanation(mut self,e:LocalizedCopy)->Self{self.0.explanation=e;self}pub fn remedy(mut self,r:Remedy)->Self{self.0.remedies.push(r);self}pub fn not_applicable(mut self,e:LocalizedCopy)->Self{self.0.status=CheckStatus::NotApplicable;self.0.explanation=e;self.0.utilization=0.0;self}
pub fn evidence_only(mut self,s:CheckStatus)->Self{self.0.computed=q0();self.0.limit=q0();self.0.utilization=0.0;self.status(s)}
pub fn informative(mut self,v:Quantity)->Self{self.0.computed=v;self.0.utilization=0.0;self.status(CheckStatus::Info)}
pub fn minimum(mut self,c:Quantity,m:Quantity)->Self{let ok=c.value.is_finite()&&c.value>=m.value;self.0.utilization=if m.value<=0.0{0.0}else{ratio(m.value,c.value)};if !ok{self.0.utilization=self.0.utilization.max(1.0)}self.0.computed=c;self.0.limit=m;self.0.status=if ok{CheckStatus::Pass}else{CheckStatus::Fail};self}
pub fn utilization(mut self,c:Quantity,l:Quantity)->Self{self.0.utilization=ratio(c.value,l.value);self.0.computed=c;self.0.limit=l;self.0.status=if self.0.utilization<=1.0+1e-9{CheckStatus::Pass}else{CheckStatus::Fail};self}
pub fn build(mut self)->CheckResult{if self.0.status==CheckStatus::Fail{self.0.utilization=self.0.utilization.max(1.0)}self.0}}
#[derive(Clone,Debug,PartialEq,Default)] pub struct CheckReport{pub checks:Vec<CheckResult>} impl CheckReport{pub fn push(&mut self,c:CheckResult){self.checks.push(c)}pub fn extend(&mut self,c:impl IntoIterator<Item=CheckResult>){self.checks.extend(c)}pub fn failing(&self)->impl Iterator<Item=&CheckResult>{self.checks.iter().filter(|c|c.status==CheckStatus::Fail)}pub fn unverified(&self)->impl Iterator<Item=&CheckResult>{self.checks.iter().filter(|c|c.status==CheckStatus::UnverifiedBasis)}pub fn complies(&self)->bool{!self.checks.iter().any(|c|matches!(c.status,CheckStatus::Fail|CheckStatus::UnverifiedBasis))}}
pub fn governing_check<'a>(c:impl IntoIterator<Item=&'a CheckResult>)->Option<&'a CheckResult>{c.into_iter().reduce(|b,x|if (x.status,x.utilization)>(b.status,b.utilization){x}else{b})}
pub mod incremental_evaluation{#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope<'a> {
    #[default]
    All,
    Globals,
    Part(&'a str),
    Row(&'a str, usize),
}

impl Scope<'_> {
    pub fn admits(self, tag: &str, index: usize) -> bool {
        match self {
            Scope::All => true,
            Scope::Globals | Scope::Part(_) => false,
            Scope::Row(t, i) => t == tag && i == index,
        }
    }

    pub fn globals(self) -> bool {
        matches!(self, Scope::All | Scope::Globals)
    }

    pub fn part(self, name: &str) -> bool {
        match self {
            Scope::All | Scope::Globals => true,
            Scope::Part(n) => n == name,
            Scope::Row(..) => false,
        }
    }
}
}
#[macro_export] macro_rules! live_report{($($t:tt)*)=>{}}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,semio_framework_value::ToValue,semio_framework_value::FromValue)] pub struct LocalizedText{pub locale:String,pub text:String}
impl LocalizedText{pub fn new(l:impl Into<String>,t:impl Into<String>)->Self{Self{locale:l.into(),text:t.into()}}}
