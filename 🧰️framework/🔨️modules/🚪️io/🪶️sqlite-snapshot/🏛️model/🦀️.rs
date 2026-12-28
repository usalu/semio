//! 🏛️ Dependency-free relational SQLite interchange; https://sqlite.org/fileformat.html.

use std::collections::BTreeSet;
pub use semio_framework_value::{ValueError, ValueRefusalKind};

/// 🧾️ Keeps reported ownership, checked SQL-ledger delta, raw ledger counters and the original remaining ceiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct SqliteStageReceipt { pub declared: usize, pub actual: Option<usize>, pub before: usize, pub after: usize, pub remaining: usize }

/// 🧳️ Retains operation custody and independent settlement refusal.
#[derive(semio_framework_value::RetireOwned)]
pub enum SqliteStageFailure<T,E> {
    WorkSettlement { operation: std::result::Result<T,E>, failure: Option<SqliteStageWorkFailure>, work: SqliteStageWorkReceipt, allocation: Option<(ValueError,SqliteStageReceipt)> },
    NotStarted(ValueError),
    Operation(E),
    Settlement { operation: std::result::Result<T,E>, refusal: ValueError, receipt: Option<SqliteStageReceipt> },
}

impl<T,E> SqliteStageFailure<T,E> {
    /// 🔁️ Re-types retained operation custody without touching any refusal or receipt.
    pub fn map_operation<U>(self,mut convert:impl FnMut(T)->U)->SqliteStageFailure<U,E> {
        match self {
            Self::WorkSettlement { operation, failure, work, allocation } => SqliteStageFailure::WorkSettlement { operation: operation.map(&mut convert), failure, work, allocation },
            Self::NotStarted(error) => SqliteStageFailure::NotStarted(error),
            Self::Operation(error) => SqliteStageFailure::Operation(error),
            Self::Settlement { operation, refusal, receipt } => SqliteStageFailure::Settlement { operation: operation.map(convert), refusal, receipt },
        }
    }
}

/// 🧮️ Retains raw work debt and an independent original post refusal after counter overflow.
#[derive(semio_framework_value::RetireOwned)]
pub struct SqliteStageWorkFailure { pub before:u64, pub actual:u64, pub post_completed:bool, pub post_refusal:Option<ValueError> }
/// 🧾️ Retains declared work beside the actual original SQL ledger transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct SqliteStageWorkReceipt { pub declared:u128, pub before:u128, pub after:u128, pub actual:Option<u128> }
/// 🪙️ A native stage reports unknown work explicitly if its original counter regresses.
#[derive(semio_framework_value::RetireOwned)]
pub struct SqliteNativeStageOutcome<T,E>{pub result:std::result::Result<T,SqliteStageFailure<T,E>>,pub work:Option<u128>}
#[path="🛂️relay/🦀️.rs"]
mod relay;
#[path="🪜️format-steps/🦀️.rs"]
mod format_steps;
pub use format_steps::{newer_format,read_sqlite_format_steps,require_additive_sqlite_format,write_sqlite_format_steps,NEWER_FORMAT};

pub const SQLITE_SNAPSHOT_APPLICATION_ID: u32 = 0x534d534e;
pub const SQLITE_SNAPSHOT_USER_VERSION: u32 = 1;
pub const PAGE_SIZE: usize = 4096;

/// 📜️ Native representation choices used by artifact providers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotEncoding { Binary, Text }

impl SnapshotEncoding {
    pub fn as_str(self) -> &'static str { match self { Self::Binary => "binary", Self::Text => "text" } }
    pub fn parse(value: &str) -> Result<Self> { match value { "binary" => Ok(Self::Binary), "text" => Ok(Self::Text), _ => Err(ValueError::new(ValueRefusalKind::InvalidValue, "encoding requires binary or text")) } }
}

/// 🔢️ SQLite storage classes with owned, native scalar values.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub enum SqliteValue { Null, Integer(i64), Real(f64), Text(String), Blob(Vec<u8>) }

/// 📑️ One row with its signed SQLite rowid and semantic column values.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct SqliteRow { pub rowid: i64, pub values: Vec<SqliteValue> }

impl SqliteRow {
    pub fn integer(&self, index: usize) -> std::result::Result<i64, ValueError> { match self.values.get(index) { Some(SqliteValue::Integer(value)) => Ok(*value), _ => Err(ValueError::new(ValueRefusalKind::InvalidValue, format!("column {index} requires INTEGER"))) } }
    pub fn real(&self, index: usize) -> std::result::Result<f64, ValueError> { match self.values.get(index) { Some(SqliteValue::Real(value)) => Ok(*value), Some(SqliteValue::Integer(value)) => Ok(*value as f64), _ => Err(ValueError::new(ValueRefusalKind::InvalidValue, format!("column {index} requires REAL"))) } }
    pub fn text(&self, index: usize) -> std::result::Result<&str, ValueError> { match self.values.get(index) { Some(SqliteValue::Text(value)) => Ok(value), _ => Err(ValueError::new(ValueRefusalKind::InvalidValue, format!("column {index} requires TEXT"))) } }
    pub fn blob(&self, index: usize) -> std::result::Result<&[u8], ValueError> { match self.values.get(index) { Some(SqliteValue::Blob(value)) => Ok(value), _ => Err(ValueError::new(ValueRefusalKind::InvalidValue, format!("column {index} requires BLOB"))) } }
    pub fn optional_text(&self, index: usize) -> std::result::Result<Option<&str>, ValueError> { match self.values.get(index) { Some(SqliteValue::Text(value)) => Ok(Some(value)), Some(SqliteValue::Null) => Ok(None), _ => Err(ValueError::new(ValueRefusalKind::InvalidValue, format!("column {index} requires TEXT or NULL"))) } }
}

/// 🧱️ Handwritten domain table definition and its typed relational rows.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct SqliteTable { pub name: String, pub sql: String, pub rows: Vec<SqliteRow> }

impl SqliteTable {
    pub fn single_row(&self) -> std::result::Result<&SqliteRow, ValueError> { if self.rows.len() == 1 { Ok(&self.rows[0]) } else { Err(ValueError::new(ValueRefusalKind::InvalidValue, format!("table {} requires exactly one row", self.name))) } }
    pub fn ordered_rows(&self, ordinal_column: usize) -> std::result::Result<Vec<&SqliteRow>, ValueError> {
        let mut rows = self.rows.iter().map(|row| Ok((row.integer(ordinal_column)?, row))).collect::<std::result::Result<Vec<_>, ValueError>>()?;
        rows.sort_by_key(|(ordinal, _)| *ordinal);
        for (expected, (ordinal, _)) in rows.iter().enumerate() { if *ordinal != expected as i64 { return Err(ValueError::new(ValueRefusalKind::InvalidValue, format!("table {} requires contiguous zero-based ordinals", self.name))); } }
        Ok(rows.into_iter().map(|(_, row)| row).collect())
    }
}

/// 📦️ A relational database projected explicitly by one artifact provider.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct SqliteDatabase { pub tables: Vec<SqliteTable> }

/// ✅️ Validates one declared table and the width of every row without cloning its rows or requiring a single-table database.
pub fn validate_sqlite_table_schema(table: &SqliteTable, sql: &str, limits: SqliteDatabaseLimits) -> Result<()> {
    limit(sql.len(), limits.max_schema_bytes, ValueRefusalKind::OwnershipLimit, "relational SQLite resource limit: schema bytes")?;
    limit(table.sql.len().checked_add(table.name.len()).ok_or(ownership_limit("relational SQLite resource limit: schema bytes"))?, limits.max_schema_bytes, ValueRefusalKind::OwnershipLimit, "relational SQLite resource limit: schema bytes")?;
    let actual = parse_table(&table.sql)?; let expected = parse_table(sql)?; limit(actual.columns.len(), limits.max_columns, ValueRefusalKind::WorkLimit, "relational SQLite resource limit: columns")?;
    if !table.name.eq_ignore_ascii_case(&actual.name) || !table.name.eq_ignore_ascii_case(&expected.name) || !schema_matches(&table.sql, sql)? { return Err(invalid("artifact table schema")); }
    if table.rows.iter().any(|row| row.values.len() != expected.columns.len()) { return Err(invalid("artifact table column count")); }
    Ok(())
}

/// 🗃️ Validates an artifact's declared relational contract without normalizing quoted syntax into keywords.
pub fn validate_sqlite_database_schema(database: &SqliteDatabase, sql: &str, limits: SqliteDatabaseLimits) -> Result<()> {
    limit(sql.len(), limits.max_schema_bytes, ValueRefusalKind::OwnershipLimit, "relational SQLite resource limit: schema bytes")?; limit(database.tables.len(), limits.max_tables, ValueRefusalKind::WorkLimit, "relational SQLite resource limit: tables")?;
    let mut bytes = 0usize; for table in &database.tables { bytes = bytes.checked_add(table.sql.len()).and_then(|sum| sum.checked_add(table.name.len())).ok_or(ownership_limit("relational SQLite resource limit: schema bytes"))?; limit(bytes, limits.max_schema_bytes, ValueRefusalKind::OwnershipLimit, "relational SQLite resource limit: schema bytes")?; }
    let expected = SqliteDatabase::from_schema(sql)?;
    if database.tables.len() != expected.tables.len() { return Err(invalid("artifact table count")); }
    let mut names = BTreeSet::new();
    for table in &database.tables {
        if !names.insert(table.name.to_ascii_lowercase()) { return Err(invalid("artifact duplicate table name")); }
        let declared = expected.tables.iter().find(|declared| declared.name.eq_ignore_ascii_case(&table.name)).ok_or(invalid("artifact table name"))?;
        validate_sqlite_table_schema(table, &declared.sql, limits)?;
    }
    Ok(())
}

impl SqliteDatabase {
    pub fn from_schema(sql: &str) -> Result<Self> {
        let tokens = lex(sql)?;
        let mut start = 0;
        let mut tables = Vec::new();
        for end in 0..=tokens.len() {
            if end != tokens.len() && (tokens[end].quoted || tokens[end].literal || tokens[end].text != ";") { continue; }
            if start < end {
                let statement = sql[tokens[start].start..tokens[end - 1].end].trim();
                let definition = parse_table(statement)?;
                if tables.iter().any(|table: &SqliteTable| table.name.eq_ignore_ascii_case(&definition.name)) { return Err(invalid("duplicate table name")); }
                tables.push(SqliteTable { name: definition.name, sql: statement.into(), rows: Vec::new() });
            }
            start = end + 1;
        }
        Ok(Self { tables })
    }

    pub fn table(&self, name: &str) -> std::result::Result<&SqliteTable, ValueError> { self.tables.iter().find(|table| table.name.eq_ignore_ascii_case(name)).ok_or_else(|| ValueError::new(ValueRefusalKind::InvalidValue, format!("missing table {name}"))) }
    pub fn table_mut(&mut self, name: &str) -> std::result::Result<&mut SqliteTable, ValueError> { self.tables.iter_mut().find(|table| table.name.eq_ignore_ascii_case(name)).ok_or_else(|| ValueError::new(ValueRefusalKind::InvalidValue, format!("missing table {name}"))) }
}

/// 📏️ Allocation and structure bounds applied before untrusted lengths allocate.
#[derive(Clone, Copy, Debug)]
pub struct SqliteDatabaseLimits {
    pub max_file_bytes: usize,
    pub max_value_bytes: usize,
    pub max_allocation_bytes: usize,
    pub max_schema_bytes: usize,
    pub max_rows: usize,
    pub max_columns: usize,
    pub max_tables: usize,
    pub max_pages: usize,
}

impl Default for SqliteDatabaseLimits {
    fn default() -> Self { Self { max_file_bytes: 272 * 1024 * 1024, max_value_bytes: 256 * 1024 * 1024, max_allocation_bytes: 512 * 1024 * 1024, max_schema_bytes: 4 * 1024 * 1024, max_rows: 1_000_000, max_columns: 1024, max_tables: 4096, max_pages: 1_000_000 } }
}

/// 🧭️ Transfer and artifact projection stages share one cancellation boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SqliteSnapshotPhase { ReadPages, WritePages, ProjectSnapshot, ReconstructSnapshot, DecodeNative, EncodeNative }

/// ⏱️ Stage-local progress; physical import counts visited pages, and false cancels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SqliteSnapshotProgress { pub phase: SqliteSnapshotPhase, pub completed: usize, pub total: usize }

/// 🪢️ Allocation custody lent to one SQLite stage: local when the SQL ledger alone admits the backing, forwarded when an original port quotes every allocation.
pub enum StageAllocation<'a>{Local,Forwarded(&'a mut (dyn semio_framework_value::native_encoding::NativeSendAllocationLoan+'a))}
type DecodeControl<'c>=semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'c>;
type ForwardedDecodeControl<'c>=semio_framework_value_native_owned::native_decoding::NativeForwardedDecodeControl<'c>;
/// 🛬️ The stage's native decode control over its custody.
pub enum StageDecode<'c>{Local(DecodeControl<'c>),Forwarded(ForwardedDecodeControl<'c>)}
impl<'c> std::ops::Deref for StageDecode<'c>{type Target=DecodeControl<'c>;fn deref(&self)->&Self::Target{match self{Self::Local(control)=>control,Self::Forwarded(control)=>control}}}
impl<'c> std::ops::DerefMut for StageDecode<'c>{fn deref_mut(&mut self)->&mut Self::Target{match self{Self::Local(control)=>control,Self::Forwarded(control)=>control}}}
/// 🛫️ The stage's native encode control over its custody.
pub enum StageEncode<'c>{Local(semio_framework_value::NativeEncodeControl<'c>),Forwarded(semio_framework_value::native_encoding::NativeForwardedEncodeControl<'c>)}
impl<'c> std::ops::Deref for StageEncode<'c>{type Target=semio_framework_value::NativeEncodeControl<'c>;fn deref(&self)->&Self::Target{match self{Self::Local(control)=>control,Self::Forwarded(control)=>control}}}
impl<'c> std::ops::DerefMut for StageEncode<'c>{fn deref_mut(&mut self)->&mut Self::Target{match self{Self::Local(control)=>control,Self::Forwarded(control)=>control}}}
impl<'a> StageAllocation<'a>{
    /// 🛬️ Opens the stage's native decode control over this custody.
    pub fn decode<'c>(self,maximum:usize,callback:&'c mut dyn FnMut(semio_framework_value_native_owned::native_decoding::NativeDecodeProgress)->bool)->StageDecode<'c> where 'a:'c{
        match self{Self::Local=>StageDecode::Local(DecodeControl::new(maximum,callback)),Self::Forwarded(loan)=>StageDecode::Forwarded(DecodeControl::new_forwarded(maximum,callback,loan))}
    }
    /// 🛫️ Opens the stage's native encode control over this custody.
    pub fn encode<'c>(self,maximum:usize,callback:&'c mut dyn FnMut(semio_framework_value::native_encoding::NativeEncodeProgress)->bool)->StageEncode<'c> where 'a:'c{
        match self{Self::Local=>StageEncode::Local(semio_framework_value::NativeEncodeControl::new(maximum,callback)),Self::Forwarded(loan)=>StageEncode::Forwarded(semio_framework_value::NativeEncodeControl::new_forwarded(maximum,callback,loan))}
    }
}

/// 🛑️ One progress and cancellation authority spanning typed projection and physical I/O.
pub struct SqliteSnapshotControl<'a> { required_allocation:bool, forwarded_bytes:usize, allocation:Option<&'a mut (dyn semio_framework_value::native_encoding::NativeSendAllocationLoan+'a)>, native_retirement:Option<&'a mut semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient>, callback: &'a mut dyn FnMut(SqliteSnapshotProgress) -> bool, limits: SqliteDatabaseLimits, ledger: SqliteSnapshotLedgerSlot<'a> }

/// 🔐️ Borrows one original control and restores its preceding allocation requirement on lexical close.
pub struct SqliteSnapshotReceivingControl<'scope,'caller>{control:&'scope mut SqliteSnapshotControl<'caller>,previous:bool}
impl<'scope,'caller> std::ops::Deref for SqliteSnapshotReceivingControl<'scope,'caller>{type Target=SqliteSnapshotControl<'caller>;fn deref(&self)->&Self::Target{self.control}}
impl std::ops::DerefMut for SqliteSnapshotReceivingControl<'_,'_>{fn deref_mut(&mut self)->&mut Self::Target{self.control}}
impl Drop for SqliteSnapshotReceivingControl<'_,'_>{fn drop(&mut self){self.control.required_allocation=self.previous;}}

/// 🪪️ The ledger is owned by the root control and lent, never copied, to nested children.
pub(crate) enum SqliteSnapshotLedgerSlot<'a> { Owned(SqliteSnapshotLedger), Lent(&'a mut SqliteSnapshotLedger) }
impl std::ops::Deref for SqliteSnapshotLedgerSlot<'_> { type Target = SqliteSnapshotLedger; fn deref(&self) -> &SqliteSnapshotLedger { match self { Self::Owned(ledger) => ledger, Self::Lent(ledger) => ledger } } }
impl std::ops::DerefMut for SqliteSnapshotLedgerSlot<'_> { fn deref_mut(&mut self) -> &mut SqliteSnapshotLedger { match self { Self::Owned(ledger) => ledger, Self::Lent(ledger) => ledger } } }

/// 🧾️ Cumulative physical and native admission shared by every stage of one transfer.
#[derive(Default)]
pub(crate) struct SqliteSnapshotLedger { pub(crate) work_baseline:u64, pub(crate) performed_work:u64, pub(crate) reconstruction_bytes: usize, pub(crate) reconstruction_units: usize, pub(crate) reconstruction_scalar_bytes: usize, pub(crate) allocation_bytes: usize, pub(crate) physical_read_progress: Option<SqliteSnapshotProgress> }

impl<'a> SqliteSnapshotControl<'a> {
    /// 🧮️ Reports explicitly performed SQL producer actions independently of receipt items.
    pub fn performed_work(&self)->u64{self.ledger.performed_work}
    /// ✍️ Records a selected admitted producer action before its fallible effect.
    pub fn record_performed_work(&mut self,units:u64)->std::result::Result<(),ValueError>{self.ledger.performed_work=self.ledger.performed_work.checked_add(units).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"SQLite producer work counter overflow"))?;Ok(())}


    pub fn new(callback: &'a mut dyn FnMut(SqliteSnapshotProgress) -> bool, limits: SqliteDatabaseLimits) -> Self { Self { required_allocation:false, forwarded_bytes:0, allocation:None, native_retirement:None, callback, limits, ledger: SqliteSnapshotLedgerSlot::Owned(SqliteSnapshotLedger::default()) } }
    /// 📩️ Requires an actual original allocation port for each new nonzero cold backing while this loan remains open.
    pub fn receiving_scope(&mut self)->SqliteSnapshotReceivingControl<'_,'a>{let previous=self.required_allocation;self.required_allocation=true;SqliteSnapshotReceivingControl{control:self,previous}}
    /// 🛂️ Binds physical SQLite reservations to the original receiving allocation port.
    pub fn new_forwarded(callback:&'a mut dyn FnMut(SqliteSnapshotProgress)->bool,limits:SqliteDatabaseLimits,allocation:&'a mut (dyn semio_framework_value::native_encoding::NativeSendAllocationLoan+'a))->Self{let mut control=Self::new(callback,limits);control.allocation=Some(allocation);control}
    /// 📖️ Observes the same admitted physical page prefix across nested receivers.
    pub fn physical_read_progress(&self)->Option<SqliteSnapshotProgress>{self.ledger.physical_read_progress}
    /// 🫴️ Retains or restores the original physical producer's page observation.
    pub fn replace_physical_read_progress(&mut self,progress:Option<SqliteSnapshotProgress>){self.ledger.physical_read_progress=progress;}
    /// 🧮️ Reports cumulative admitted reconstruction bytes.
    pub fn reconstruction_bytes(&self)->usize{self.ledger.reconstruction_bytes}
    /// 🔬️ Reports original scalar admission beside reconstructed bodies.
    pub fn reconstruction_scalar_bytes(&self)->usize{self.ledger.reconstruction_scalar_bytes}
    /// 🧩️ Reports accepted reconstruction units.
    pub fn reconstruction_units(&self)->usize{self.ledger.reconstruction_units}
    /// 💾️ Reports physical allocation admission without refunding retirement.
    pub fn allocation_bytes(&self)->usize{self.ledger.allocation_bytes}
    /// 📬️ Admits the actual reconstruction span before its original receiving slot is built.
    pub fn reserve_reconstruction(&mut self,count:usize)->Result<(usize,usize)>{
        let bytes=self.ledger.reconstruction_bytes.checked_add(count).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"native reconstruction value byte count overflow"))?;
        self.check_value_bytes(bytes.checked_add(self.ledger.reconstruction_scalar_bytes).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"native reconstruction aggregate byte count overflow"))?)?;
        let units=self.ledger.reconstruction_units.checked_add(1).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"native reconstruction unit count overflow"))?;
        if units%256==0||count>65_536{self.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,units,0)?;}
        self.ledger.reconstruction_bytes=bytes;self.ledger.reconstruction_units=units;Ok((bytes,units))
    }
    pub fn limits(&self) -> SqliteDatabaseLimits { self.limits }
    /// 💻️ Installs one explicit empty caller recipient before any retained prefix ownership is created.
    pub fn install_native_retirement_recipient(&mut self,recipient:&'a mut semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient)->std::result::Result<(),ValueError>{
        if self.native_retirement.is_some()||!semio_framework_value::ErasedSnapshotRetirement::terminal_is_empty(recipient){return Err(ownership_limit("SQLite snapshot requires one empty explicit retirement recipient"));}
        self.native_retirement=Some(recipient);Ok(())
    }
    /// 🪑️ Reserves the explicit return slot and its exact wrapper allocation before any partial owner can exist, returning every refusal's original owner.
    pub fn with_retirement_owner<T,E:From<ValueError>>(&mut self,phase:SqliteSnapshotPhase,wrapper_bytes:usize,operation:impl FnOnce(&mut Self)->(std::result::Result<T,E>,Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>))->std::result::Result<T,E>{
        self.native_retirement.as_mut().ok_or_else(||ownership_limit("SQLite snapshot has no explicit retirement recipient")).map_err(E::from)?.reserve().map_err(E::from)?;
        let prepared=self.admit_allocation_bytes(wrapper_bytes).and_then(|()|self.checkpoint(phase,0,0));
        if let Err(error)=prepared{self.native_retirement.as_mut().unwrap().settle(None);return Err(E::from(error));}
        let(result,owner)=operation(self);
        self.native_retirement.as_mut().unwrap().settle(owner);
        result
    }
    /// 🧬️ Lends the same ledger, callback and allocation port to a nested producer that retires into its own empty recipient.
    pub fn with_retirement_child<T,E:From<ValueError>>(&mut self,recipient:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient,operation:impl FnOnce(&mut SqliteSnapshotControl<'_>)->std::result::Result<T,E>)->std::result::Result<T,E>{
        if !self.native_retirement.as_ref().is_some_and(|parent|parent.is_reserved())||!semio_framework_value::ErasedSnapshotRetirement::terminal_is_empty(recipient){return Err(E::from(ownership_limit("SQLite snapshot child needs an active parent slot and an empty original recipient")));}
        let(forwarded,limits)=(self.forwarded_bytes,self.limits);
        let mut child=SqliteSnapshotControl{required_allocation:self.required_allocation,forwarded_bytes:forwarded,allocation:match self.allocation.as_mut(){Some(port)=>Some(&mut**port),None=>None},native_retirement:Some(recipient),callback:&mut*self.callback,limits,ledger:SqliteSnapshotLedgerSlot::Lent(&mut*self.ledger)};
        let result=operation(&mut child);
        let(forwarded,limits)=(child.forwarded_bytes,child.limits);drop(child);
        self.forwarded_bytes=forwarded;self.limits=limits;
        result
    }
    /// 🗄️ Lends the same ledger, callback and allocation port to a whole receiving operation whose retained prefixes retire into the caller's empty recipient, whether or not this control already has one.
    pub fn with_workspace_recipient<T,E:From<ValueError>>(&mut self,recipient:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient,operation:impl FnOnce(&mut SqliteSnapshotControl<'_>)->std::result::Result<T,E>)->std::result::Result<T,E>{
        if !semio_framework_value::ErasedSnapshotRetirement::terminal_is_empty(recipient){return Err(E::from(ownership_limit("SQLite snapshot workspace needs an empty original recipient")));}
        let(forwarded,limits)=(self.forwarded_bytes,self.limits);
        let mut child=SqliteSnapshotControl{required_allocation:self.required_allocation,forwarded_bytes:forwarded,allocation:match self.allocation.as_mut(){Some(port)=>Some(&mut**port),None=>None},native_retirement:Some(recipient),callback:&mut*self.callback,limits,ledger:SqliteSnapshotLedgerSlot::Lent(&mut*self.ledger)};
        let result=operation(&mut child);
        let(forwarded,limits)=(child.forwarded_bytes,child.limits);drop(child);
        self.forwarded_bytes=forwarded;self.limits=limits;
        result
    }
    /// 🪆️ Lends the same ledger, callback and recipient to a handwritten producer whose every allocation is charged through the original receiving port, never beyond `maximum` bytes.
    pub fn with_original_allocation<T,E:From<ValueError>>(&mut self,maximum:usize,allocation:&mut (dyn semio_framework_value::native_encoding::NativeSendAllocationLoan+'_),operation:impl FnOnce(&mut SqliteSnapshotControl<'_>)->std::result::Result<T,E>)->std::result::Result<T,E>{
        let limits=SqliteDatabaseLimits{max_allocation_bytes:self.limits.max_allocation_bytes.min(self.ledger.allocation_bytes.saturating_add(maximum)),..self.limits};
        let mut child=SqliteSnapshotControl{required_allocation:self.required_allocation,forwarded_bytes:0,allocation:Some(allocation),native_retirement:match self.native_retirement.as_mut(){Some(recipient)=>Some(&mut**recipient),None=>None},callback:&mut*self.callback,limits,ledger:SqliteSnapshotLedgerSlot::Lent(&mut*self.ledger)};
        operation(&mut child)
    }
    /// 📊️ Reports physical SQL admission independently of native bytes settled to the secondary domain ceiling.
    pub fn forwarded_owned_bytes(&self)->usize{self.forwarded_bytes}
    /// 🎚️ Settles native ownership already charged through its original allocation port.
    pub fn admit_native_allocation_bytes(&mut self,count:usize)->std::result::Result<(),ValueError>{self.ledger.allocation_bytes=self.ledger.allocation_bytes.checked_add(count).filter(|next|*next<=self.limits.max_allocation_bytes).ok_or_else(||ownership_limit("relational SQLite resource limit: allocation bytes"))?;Ok(())}
    /// 📐️ Narrows declarative input ceilings without replacing original allocation or progress authority.
    pub fn restrict_limits(&mut self,limits:SqliteDatabaseLimits)->std::result::Result<(),ValueError>{let next=SqliteDatabaseLimits{max_file_bytes:self.limits.max_file_bytes.min(limits.max_file_bytes),max_value_bytes:self.limits.max_value_bytes.min(limits.max_value_bytes),max_allocation_bytes:self.limits.max_allocation_bytes.min(limits.max_allocation_bytes),max_schema_bytes:self.limits.max_schema_bytes.min(limits.max_schema_bytes),max_rows:self.limits.max_rows.min(limits.max_rows),max_columns:self.limits.max_columns.min(limits.max_columns),max_tables:self.limits.max_tables.min(limits.max_tables),max_pages:self.limits.max_pages.min(limits.max_pages)};if self.ledger.allocation_bytes>next.max_allocation_bytes||self.ledger.reconstruction_bytes.checked_add(self.ledger.reconstruction_scalar_bytes).is_none_or(|owned|owned>next.max_value_bytes){return Err(ownership_limit("relational SQLite resource limit: narrowed original snapshot allowance"))}self.limits=next;Ok(())}

    /// ⏪️ Remaining cumulative backing admission, independent of semantic payload bytes.
    pub fn allocation_remaining_bytes(&self) -> usize { self.limits.max_allocation_bytes - self.ledger.allocation_bytes }
    /// 🏗️ Admits one concrete owned backing allocation before construction; retirement never refunds it.
    pub fn admit_allocation_bytes(&mut self, count: usize) -> std::result::Result<(), ValueError> {
        let next = self.ledger.allocation_bytes.checked_add(count).filter(|next| *next <= self.limits.max_allocation_bytes).ok_or_else(|| ownership_limit("relational SQLite resource limit: allocation bytes"))?;
        if count!=0&&self.required_allocation&&self.allocation.is_none(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"SQLite backing requires the original receiving allocation port"));}
        let forwarded_maximum=self.forwarded_bytes.checked_add(self.allocation_remaining_bytes()).ok_or_else(||ownership_limit("relational SQLite resource limit: forwarded allocation ceiling"))?;
        if let Some(port)=self.allocation.as_deref_mut(){relay::admit(port,semio_framework_value::native_encoding::NativeAllocationRequest{bytes:count,owned_bytes:self.forwarded_bytes,next_owned_bytes:self.forwarded_bytes.checked_add(count).ok_or_else(||ownership_limit("relational SQLite resource limit: forwarded allocation bytes"))?,maximum_bytes:forwarded_maximum})?;}
        self.forwarded_bytes=self.forwarded_bytes.checked_add(count).ok_or_else(||ownership_limit("relational SQLite resource limit: forwarded allocation bytes"))?;
        self.ledger.allocation_bytes = next;
        Ok(())
    }
    /// ⬅️ Runs one imperative producer under a stage-local allocation authority and settles its admitted backing; without an original port the SQL ledger is the only custody and the stage owns its native control locally.
    pub fn allocation_stage<R>(&mut self,phase:SqliteSnapshotPhase,operation:impl FnOnce(usize,&mut dyn FnMut(usize,usize)->bool,StageAllocation<'_>)->(R,usize))->std::result::Result<R,ValueError>{
        self.checkpoint(phase,0,0)?;
        let remaining=self.allocation_remaining_bytes();let before=self.ledger.allocation_bytes;let maximum=self.limits.max_allocation_bytes;let physical=self.ledger.physical_read_progress;let required=self.required_allocation;
        if self.allocation.is_none(){
            let callback=&mut self.callback;
            let mut progress=|completed,total|callback(if phase==SqliteSnapshotPhase::ReadPages{physical.unwrap_or(SqliteSnapshotProgress{phase,completed,total})}else{SqliteSnapshotProgress{phase,completed,total}});
            let(result,declared)=operation(remaining,&mut progress,StageAllocation::Local);
            if declared!=0&&required{return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"SQLite backing requires the original receiving allocation port"))}
            let next=self.ledger.allocation_bytes.checked_add(declared).filter(|next|*next<=maximum).ok_or_else(||ownership_limit("relational SQLite resource limit: allocation bytes"))?;
            self.forwarded_bytes=self.forwarded_bytes.checked_add(declared).ok_or_else(||ownership_limit("relational SQLite resource limit: forwarded allocation bytes"))?;
            self.ledger.allocation_bytes=next;
            return Ok(result)
        }
        let settled={
            let callback=&mut self.callback;let forwarded=&mut self.forwarded_bytes;
            let parent=match self.allocation.as_mut(){Some(port)=>Some(&mut **port as &mut (dyn semio_framework_value::native_encoding::NativeSendAllocationLoan+'_)),None=>None};
            let owned=&mut self.ledger.allocation_bytes;
            let mut turn=relay::StageRelayTurn::new(owned,forwarded,maximum,required,parent);
            let mut authority=semio_framework_value_control_contract::NativeAllocationAuthority::new(relay::StageRelay);
            let mut progress=|completed,total|callback(if phase==SqliteSnapshotPhase::ReadPages{physical.unwrap_or(SqliteSnapshotProgress{phase,completed,total})}else{SqliteSnapshotProgress{phase,completed,total}});
            let run=authority.with_send_loan(&mut turn,|loan|operation(remaining,&mut progress,StageAllocation::Forwarded(loan)));
            let empty=turn.terminal_is_empty();
            match authority.into_port(){Ok(_)=>{},Err(stuck)=>std::mem::forget(stuck)}
            if empty{run}else{Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SQLite stage left an unsettled original allocation transaction"))}
        };
        let(result,declared)=settled?;
        if self.ledger.allocation_bytes.checked_sub(before)!=Some(declared){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SQLite stage reservation ledger differs from actual admitted allocations"))}
        Ok(result)
    }
    /// 🎭️ Settles the secondary SQL ceiling after an original native controller admitted every allocation.
    pub fn allocation_stage_native<T,E>(&mut self,phase:SqliteSnapshotPhase,operation:impl FnOnce(usize,&mut dyn FnMut(usize,usize)->bool)->(semio_framework_value::RetainedWorkOutcome<T,E>,usize,SqliteStageWorkReceipt))->SqliteNativeStageOutcome<T,E>{
        if let Err(error)=self.checkpoint(phase,0,0){return SqliteNativeStageOutcome{result:Err(SqliteStageFailure::NotStarted(error)),work:Some(0)}}let remaining=self.allocation_remaining_bytes();let(turn,owned,work)={let mut progress=|completed,total|self.accept_progress(phase,completed,total);operation(remaining,&mut progress)};let allocation=match self.ledger.allocation_bytes.checked_add(owned).filter(|next|*next<=self.limits.max_allocation_bytes){Some(next)=>{self.ledger.allocation_bytes=next;None},None=>Some((ownership_limit("relational SQLite resource limit: allocation bytes"),SqliteStageReceipt{declared:owned,actual:Some(0),before:self.ledger.allocation_bytes,after:self.ledger.allocation_bytes,remaining}))};let actual=work.after.checked_sub(work.before);let result=if actual.is_none()||actual!=work.actual||actual!=Some(work.declared)||u128::from(work.declared)!=turn.work{Err(SqliteStageFailure::WorkSettlement{operation:turn.result,failure:None,work,allocation})}else{match allocation{Some((refusal,receipt))=>Err(SqliteStageFailure::Settlement{operation:turn.result,refusal,receipt:Some(receipt)}),None=>turn.result.map_err(SqliteStageFailure::Operation)}};SqliteNativeStageOutcome{result,work:actual}
    }
    pub fn check_rows(&self, count: usize) -> std::result::Result<(), ValueError> { limit(count, self.limits.max_rows, ValueRefusalKind::WorkLimit, "relational SQLite resource limit: rows") }
    pub fn check_value_bytes(&self, count: usize) -> std::result::Result<(), ValueError> { limit(count, self.limits.max_value_bytes, ValueRefusalKind::OwnershipLimit, "relational SQLite resource limit: value bytes") }
    /// 🧲️ Exposes remaining reconstruction ownership before a native allocator starts.
    pub fn reconstruction_remaining_bytes(&self) -> std::result::Result<usize,ValueError> {
        let used=self.ledger.reconstruction_bytes.checked_add(self.ledger.reconstruction_scalar_bytes).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "native reconstruction aggregate byte count overflow"))?;
        self.limits.max_value_bytes.checked_sub(used).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit, "native reconstruction ownership exceeds caller limit"))
    }
    /// 📥️ Retains the actual admitted native allocator ledger across domain constructions.
    pub fn admit_reconstruction_bytes(&mut self,count:usize) -> std::result::Result<(),ValueError> {
        if count>self.reconstruction_remaining_bytes()?{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "native reconstruction ownership exceeds caller limit"))}
        self.ledger.reconstruction_bytes=self.ledger.reconstruction_bytes.checked_add(count).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "native reconstruction value byte count overflow"))?;
        Ok(())
    }
    /// 🔏️ Retains original borrowed scalar admission without allocating an error cause.
    pub fn admit_reconstruction_scalar_bytes(&mut self,count:usize)->std::result::Result<(),ValueError>{if count>self.limits.max_value_bytes{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"SQLite original scalar values exceed their ceiling"))}self.ledger.reconstruction_scalar_bytes=self.ledger.reconstruction_scalar_bytes.max(count);Ok(())}
    pub fn check_database(&mut self, database: &SqliteDatabase, phase: SqliteSnapshotPhase) -> std::result::Result<(), ValueError> {
        self.checkpoint(phase, 0, 0)?; let total = database.tables.iter().try_fold(0usize, |count, table| count.checked_add(table.rows.len()).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "SQLite row count overflow")))?; self.check_rows(total)?; let mut rows = 0usize; let mut bytes = 0usize; let mut scalar_bytes = 0usize;
        for table in &database.tables { for row in &table.rows { rows = rows.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "SQLite row count overflow"))?; self.check_rows(rows)?; for value in &row.values { let size = value_size(value); bytes = bytes.checked_add(size).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "SQLite value byte count overflow"))?; if matches!(value, SqliteValue::Integer(_) | SqliteValue::Real(_)) { scalar_bytes = scalar_bytes.checked_add(size).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "SQLite scalar byte count overflow"))?; } self.check_value_bytes(bytes)?; } if rows % 256 == 0 { self.checkpoint(phase, rows, total)?; } } }
        if phase == SqliteSnapshotPhase::ReconstructSnapshot { self.ledger.reconstruction_scalar_bytes = self.ledger.reconstruction_scalar_bytes.max(scalar_bytes); }
        self.checkpoint(phase, rows, total)
    }
    fn accept_progress(&mut self, phase: SqliteSnapshotPhase, completed: usize, total: usize) -> bool { let progress=if phase==SqliteSnapshotPhase::ReadPages{self.ledger.physical_read_progress.unwrap_or(SqliteSnapshotProgress { phase, completed, total })}else{SqliteSnapshotProgress { phase, completed, total }};(self.callback)(progress) }
    /// 👁️ Observes an original native prefix without constructing a second cancellation diagnostic.
    pub fn observe_progress(&mut self,phase:SqliteSnapshotPhase,completed:usize,total:usize)->bool{self.accept_progress(phase,completed,total)}
    pub fn checkpoint(&mut self, phase: SqliteSnapshotPhase, completed: usize, total: usize) -> std::result::Result<(), ValueError> { if self.accept_progress(phase,completed,total) { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::Canceled, "relational SQLite transfer cancelled")) } }
}


pub type Result<T,E=ValueError> = std::result::Result<T,E>;

pub fn invalid(reason: &str) -> ValueError { ValueError::new(ValueRefusalKind::InvalidValue, format!("invalid relational SQLite: {reason}")) }
pub fn ownership_limit(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::OwnershipLimit, message) }
pub fn limit(value: usize, maximum: usize, kind: ValueRefusalKind, message: &'static str) -> Result<()> { if value > maximum { Err(ValueError::literal(kind, message)) } else { Ok(()) } }
pub fn checkpoint(callback: &mut dyn FnMut(SqliteSnapshotProgress) -> bool, phase: SqliteSnapshotPhase, completed: usize, total: usize) -> Result<()> { if callback(SqliteSnapshotProgress { phase, completed, total }) { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::Canceled, "relational SQLite transfer cancelled")) } }
pub fn put_u16(bytes: &mut [u8], at: usize, value: usize) { bytes[at..at + 2].copy_from_slice(&(value as u16).to_be_bytes()); }
pub fn put_u32(bytes: &mut [u8], at: usize, value: u32) { bytes[at..at + 4].copy_from_slice(&value.to_be_bytes()); }
pub fn u16_at(bytes: &[u8], at: usize) -> Result<usize> { let value = bytes.get(at..at + 2).ok_or(invalid("truncated integer"))?; Ok(u16::from_be_bytes([value[0], value[1]]) as usize) }
pub fn u32_at(bytes: &[u8], at: usize) -> Result<u32> { let value = bytes.get(at..at + 4).ok_or(invalid("truncated integer"))?; Ok(u32::from_be_bytes([value[0], value[1], value[2], value[3]])) }

pub fn varint(mut value: u64) -> Vec<u8> {
    if value > 0x00ff_ffff_ffff_ffff { let mut bytes = vec![0; 9]; bytes[8] = value as u8; value >>= 8; for index in (0..8).rev() { bytes[index] = (value as u8 & 0x7f) | 0x80; value >>= 7; } return bytes; }
    let mut bytes = vec![value as u8 & 0x7f]; value >>= 7; while value != 0 { bytes.push((value as u8 & 0x7f) | 0x80); value >>= 7; } bytes.reverse(); bytes
}

pub fn read_varint(bytes: &[u8], at: &mut usize) -> Result<u64> {
    let mut value = 0; for index in 0..9 { let byte = *bytes.get(*at).ok_or(invalid("truncated varint"))?; *at += 1; if index == 8 { return Ok((value << 8) | byte as u64); } value = (value << 7) | (byte & 0x7f) as u64; if byte & 0x80 == 0 { return Ok(value); } } Err(invalid("invalid varint"))
}

pub fn local_payload(length: usize, usable: usize) -> usize { if length <= usable - 35 { return length; } let minimum = (usable - 12) * 32 / 255 - 23; let candidate = minimum + (length - minimum) % (usable - 4); if candidate <= usable - 35 { candidate } else { minimum } }

#[derive(Clone)]
pub struct Token { pub text: String, pub quoted: bool, pub literal: bool, pub start: usize, pub end: usize }

impl Token { pub fn keyword(&self, value: &str) -> bool { !self.quoted && !self.literal && self.text.eq_ignore_ascii_case(value) } }

pub fn lex(sql: &str) -> Result<Vec<Token>> {
    let bytes = sql.as_bytes(); let mut at = 0; let mut tokens = Vec::new();
    while at < bytes.len() {
        if bytes[at].is_ascii_whitespace() { at += 1; continue; }
        if bytes[at..].starts_with(b"--") { at += 2; while at < bytes.len() && bytes[at] != b'\n' { at += 1; } continue; }
        if bytes[at..].starts_with(b"/*") { at += 2; while at + 1 < bytes.len() && !bytes[at..].starts_with(b"*/") { at += 1; } if at + 1 >= bytes.len() { return Err(invalid("unterminated SQL comment")); } at += 2; continue; }
        let start = at; let mut text = String::new(); let quoted = matches!(bytes[at], b'"' | b'`' | b'['); let literal = bytes[at] == b'\'';
        if quoted || literal {
            let close = if bytes[at] == b'[' { b']' } else { bytes[at] }; at += 1; let mut segment = at;
            loop { if at >= bytes.len() { return Err(invalid("unterminated SQL quote")); } if bytes[at] == close { text.push_str(&sql[segment..at]); at += 1; if close != b']' && bytes.get(at) == Some(&close) { text.push(close as char); at += 1; segment = at; } else { break; } } else { at += 1; } }
        } else if bytes[at].is_ascii_alphanumeric() || bytes[at] == b'_' || bytes[at] >= 128 {
            at += 1; while at < bytes.len() && (bytes[at].is_ascii_alphanumeric() || bytes[at] == b'_' || bytes[at] >= 128) { at += 1; } text.push_str(&sql[start..at]);
        } else { text.push(bytes[at] as char); at += 1; }
        tokens.push(Token { text, quoted, literal, start, end: at });
    }
    Ok(tokens)
}

pub fn schema_matches(actual: &str, expected: &str) -> Result<bool> {
    let trim = |mut tokens: Vec<Token>| { while tokens.last().is_some_and(|token| token.keyword(";")) { tokens.pop(); } tokens };
    let actual_tokens = trim(lex(actual)?); let tokens = trim(lex(expected)?); if actual_tokens.len() != tokens.len() { return Ok(false); }
    let definition = parse_table(expected)?; let mut identifiers = BTreeSet::from([2usize]); let mut depth = 0usize; let mut start = false;
    let syntax = ["NOT", "NULL", "IS", "IN", "BETWEEN", "AND", "OR", "LIKE", "GLOB", "MATCH", "REGEXP", "ESCAPE", "CASE", "WHEN", "THEN", "ELSE", "END", "COLLATE", "AS"];
    for (position, token) in tokens.iter().enumerate().skip(3) {
        if !token.quoted && !token.literal && token.text == "(" { depth += 1; if depth == 1 { start = true; } continue; }
        if !token.quoted && !token.literal && token.text == ")" { depth = depth.saturating_sub(1); continue; }
        if depth == 1 && !token.quoted && !token.literal && token.text == "," { start = true; continue; }
        if start { if token.keyword("CONSTRAINT") { identifiers.insert(position + 1); } else if !["PRIMARY", "FOREIGN", "CHECK"].iter().any(|keyword| token.keyword(keyword)) { identifiers.insert(position); } start = false; }
        if token.keyword("REFERENCES") {
            identifiers.insert(position + 1);
            if tokens.get(position + 2).is_some_and(|token| token.keyword("(")) { let mut at = position + 3; while let Some(token) = tokens.get(at) { if token.keyword(")") { break; } if !token.keyword(",") { identifiers.insert(at); } at += 1; } }
        }
        if token.keyword("COLLATE") { identifiers.insert(position + 1); }
        if !token.literal && (token.quoted || !syntax.iter().any(|keyword| token.keyword(keyword))) && definition.columns.iter().any(|column| column.name.eq_ignore_ascii_case(&token.text)) { identifiers.insert(position); }
    }
    Ok(actual_tokens.iter().zip(&tokens).enumerate().all(|(position, (actual_token, expected_token))| {
        if actual_token.literal || expected_token.literal { actual_token.literal == expected_token.literal && actual[actual_token.start..actual_token.end] == expected[expected_token.start..expected_token.end] }
        else { actual_token.text.eq_ignore_ascii_case(&expected_token.text) && (identifiers.contains(&position) || actual_token.quoted == expected_token.quoted) }
    }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SqliteAffinity { Integer, Real, Text, Blob, Numeric }
/// 🧮️ Interprets an uppercased SQLite declared type using SQLite affinity precedence.
pub fn sqlite_affinity(declared: &str) -> SqliteAffinity { if declared.contains("INT") { SqliteAffinity::Integer } else if ["CHAR", "CLOB", "TEXT"].iter().any(|name| declared.contains(name)) { SqliteAffinity::Text } else if declared.is_empty() || declared.contains("BLOB") { SqliteAffinity::Blob } else if ["REAL", "FLOA", "DOUB"].iter().any(|name| declared.contains(name)) { SqliteAffinity::Real } else { SqliteAffinity::Numeric } }
pub struct Column { pub name: String, pub integer_type: bool, pub real_affinity: bool, pub affinity: SqliteAffinity, pub not_null: bool }
pub struct Definition { pub name: String, pub columns: Vec<Column>, pub primary_key: Option<usize> }

pub fn parse_table(sql: &str) -> Result<Definition> {
    let tokens = lex(sql)?;
    if tokens.len() < 5 || !tokens[0].keyword("CREATE") || !tokens[1].keyword("TABLE") || tokens[2].literal || tokens[2].text.is_empty() || tokens[3].text != "(" { return Err(invalid("expected CREATE TABLE")); }
    if tokens.iter().any(|token| ["UNIQUE", "AUTOINCREMENT", "WITHOUT", "DESC", "GENERATED"].iter().any(|keyword| token.keyword(keyword))) { return Err(invalid("unsupported implicit index or table feature")); }
    let name = tokens[2].text.clone();
    if name.to_ascii_lowercase().starts_with("sqlite_") { return Err(invalid("reserved table name")); }
    let mut groups = Vec::new(); let mut depth = 1; let mut start = 4; let mut close = None;
    for (at, token) in tokens.iter().enumerate().skip(4) {
        if token.quoted || token.literal { continue; }
        match token.text.as_str() { "(" => depth += 1, ")" => { depth -= 1; if depth == 0 { if start < at { groups.push(&tokens[start..at]); } close = Some(at); break; } }, "," if depth == 1 => { if start == at { return Err(invalid("empty column definition")); } groups.push(&tokens[start..at]); start = at + 1; }, _ => {} }
    }
    let close = close.ok_or(invalid("unbalanced table definition"))?;
    if tokens[close + 1..].iter().any(|token| token.text != ";") || groups.is_empty() { return Err(invalid("unsupported table suffix or empty table")); }
    let mut columns = Vec::new(); let mut primary_name = None;
    for mut group in groups {
        if group[0].keyword("CONSTRAINT") { if group.len() < 3 { return Err(invalid("incomplete named constraint")); } group = &group[2..]; }
        if group[0].keyword("PRIMARY") {
            if group.len() < 5 || !group[1].keyword("KEY") || group[2].text != "(" || group.last().is_none_or(|token| token.text != ")") || (group.len() != 5 && !(group.len() == 6 && group[4].keyword("ASC"))) || primary_name.is_some() { return Err(invalid("unsupported table primary key")); }
            primary_name = Some(group[3].text.clone()); continue;
        }
        if group[0].keyword("FOREIGN") || group[0].keyword("CHECK") { continue; }
        if group[0].literal || group[0].text.is_empty() || columns.iter().any(|column: &Column| column.name.eq_ignore_ascii_case(&group[0].text)) { return Err(invalid("invalid or duplicate column")); }
        let constraints = ["PRIMARY", "NOT", "NULL", "DEFAULT", "CHECK", "REFERENCES", "COLLATE", "CONSTRAINT"];
        let type_end = (1..group.len()).find(|index| constraints.iter().any(|keyword| group[*index].keyword(keyword))).unwrap_or(group.len());
        let declared = group[1..type_end].iter().map(|token| token.text.as_str()).collect::<Vec<_>>().join(" ").to_ascii_uppercase();
        let integer_type = declared == "INTEGER";
        let affinity = sqlite_affinity(&declared);
        let real_affinity = affinity == SqliteAffinity::Real;
        let mut depth = 0; let mut not_null = false;
        for (index, token) in group.iter().enumerate() {
            if token.quoted || token.literal { continue; }
            if token.text == "(" { depth += 1; } else if token.text == ")" { depth -= 1; } else if depth == 0 && token.keyword("NOT") && group.get(index + 1).is_some_and(|token| token.keyword("NULL")) { not_null = true; }
        }
        if group.windows(2).any(|pair| pair[0].keyword("PRIMARY") && pair[1].keyword("KEY")) { if primary_name.is_some() { return Err(invalid("multiple primary keys")); } primary_name = Some(group[0].text.clone()); }
        columns.push(Column { name: group[0].text.clone(), integer_type, real_affinity, affinity, not_null });
    }
    if columns.is_empty() { return Err(invalid("table has no columns")); }
    let primary_key = if let Some(primary) = primary_name { let index = columns.iter().position(|column| column.name.eq_ignore_ascii_case(&primary)).ok_or(invalid("unknown primary key column"))?; if !columns[index].integer_type { return Err(invalid("non-INTEGER primary key creates implicit index")); } Some(index) } else { None };
    Ok(Definition { name, columns, primary_key })
}

pub fn value_size(value: &SqliteValue) -> usize { match value { SqliteValue::Null => 0, SqliteValue::Integer(_) | SqliteValue::Real(_) => 8, SqliteValue::Text(value) => value.len(), SqliteValue::Blob(value) => value.len() } }



