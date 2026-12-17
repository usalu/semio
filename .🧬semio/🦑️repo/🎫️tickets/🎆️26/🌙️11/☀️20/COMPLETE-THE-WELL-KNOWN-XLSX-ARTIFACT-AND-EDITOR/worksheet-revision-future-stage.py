import hashlib, json
from pathlib import Path
ticket=Path(__file__).resolve().parent
fe=Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
relative=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")/"✏️editor"/"📖️worksheet-read"
up=fe/relative
generated=ticket/"🗑️generated"
out=generated/"rev-future"
out.mkdir(exist_ok=True)
entries=[]
def patch(s, old, new):
    assert s.count(old)==1, old
    return s.replace(old,new)
def stage(name,s,base,dest=None):
    f=out/name
    with f.open("x") as handle: handle.write(s)
    digest=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
    entries.append({"candidate":name,"dest":str(relative/(dest or name)),"prior":digest(base),"sha256":digest(f)})
owner=generated/"rev-owner"/"source.rs"
extra="""    pub(super) fn issued_by(&self, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &StepContext<'_>) -> bool {
        !cx.original_retirement_active() && self.binding.matches(cx)
            && self.generation == generation && self.revision == revision
            && std::ptr::eq(self.snapshot(), owner.as_ref())
    }

    pub(super) fn lease(&self) -> (usize, u16, u64) { self.lease }

"""
s=owner.read_text()
start=s.index("    fn matches(&self")
stage("source.rs",s[:start]+extra+s[start:],owner,"reserved-revision-source.rs")
base=generated/"rev-work"/"revision.rs"
s=base.read_text()
a=s.index("/// 📦 Returns the same cursor")
z=s.index("/// 🔐 Binds the future",a)
common="""use super::reserved_revision_source::ReservedWorksheetRevisionSource;

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::OriginalWorksheetRead {}
    impl Sealed for super::ReservedWorksheetRevisionSource {}
}

/// 🧷 Supplies the immutable worksheet and exact issuing lease held in the pinned future.
pub trait WorksheetRevisionSource: sealed::Sealed + Send + Sync + 'static {
    #[doc(hidden)]
    fn revision_snapshot(&self) -> &XlsxSnapshot;
    #[doc(hidden)]
    fn revision_lease(&self) -> Option<(usize, u16, u64)>;
    #[doc(hidden)]
    fn revision_issued_by(&self, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &StepContext<'_>) -> bool;
    #[doc(hidden)]
    fn revision_can_continue(&self) -> bool;
}

impl WorksheetRevisionSource for OriginalWorksheetRead {
    fn revision_snapshot(&self) -> &XlsxSnapshot { self.snapshot() }
    fn revision_lease(&self) -> Option<(usize, u16, u64)> { self.lease() }
    fn revision_issued_by(&self, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &StepContext<'_>) -> bool {
        self.matches_turn(cx) && self.matches(generation, revision, owner)
    }
    fn revision_can_continue(&self) -> bool { self.current() }
}

impl WorksheetRevisionSource for ReservedWorksheetRevisionSource {
    fn revision_snapshot(&self) -> &XlsxSnapshot { self.snapshot() }
    fn revision_lease(&self) -> Option<(usize, u16, u64)> { Some(self.lease()) }
    fn revision_issued_by(&self, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &StepContext<'_>) -> bool {
        self.issued_by(generation, revision, owner, cx)
    }
    fn revision_can_continue(&self) -> bool { true }
}

/// 📦 Returns the exact cursor, source owner and turn control.
pub type WorksheetRevisionOutput<S = OriginalWorksheetRead> = (Box<WorksheetAddressCursor>, S, Arc<Mutex<RevisionPollTurn>>, Result<(), &'static str>);
/// 🧷 Holds the cursor and source in the separately funded pinned allocation.
pub type WorksheetRevisionFuture<S = OriginalWorksheetRead> = Pin<Box<dyn Future<Output = WorksheetRevisionOutput<S>> + Send>>;

/// 🧵 Runs the live cursor without cloning either owner.
pub(super) async fn run<S: WorksheetRevisionSource>(
    cursor: Box<WorksheetAddressCursor>, source: S, control: Arc<Mutex<RevisionPollTurn>>,
) -> WorksheetRevisionOutput<S> {
    let (cursor, source, result) = cursor.into_retained_revision(
        source, S::revision_snapshot, control.as_ref(), S::revision_can_continue,
    ).await;
    (cursor, source, control, result)
}

"""
s=s[:a]+common+s[z:]
stage("revision.rs",s,base)
with (out/"common.rs").open("x") as f: f.write(common)
base=up/"future-birth.rs"
s=base.read_text()
s=patch(s,"use super::{OriginalWorksheetRead,revision::{self,WorksheetRevisionFuture,WorksheetRevisionOutput}};",
    """use super::{OriginalWorksheetRead, WorksheetReadView, reserved_revision_source::ReservedWorksheetRevisionSource,
    revision::{self, WorksheetRevisionFuture, WorksheetRevisionOutput, WorksheetRevisionSource}};""")
s=patch(s,"fn future_layout<F:Future<Output=WorksheetRevisionOutput>+Send+'static>(_:impl FnOnce(Box<WorksheetAddressCursor>,OriginalWorksheetRead,Arc<Mutex<RevisionPollTurn>>)->F)->Layout{Layout::new::<F>()}",
    "fn future_layout<S, F: Future<Output = WorksheetRevisionOutput<S>> + Send + 'static>(_: impl FnOnce(Box<WorksheetAddressCursor>, S, Arc<Mutex<RevisionPollTurn>>) -> F) -> Layout { Layout::new::<F>() }")
s=patch(s,"fn write_future<F:Future<Output=WorksheetRevisionOutput>+Send+'static>(pointer:NonNull<u8>,factory:impl FnOnce()->F)->WorksheetRevisionFuture{",
    "fn write_future<S, F: Future<Output = WorksheetRevisionOutput<S>> + Send + 'static>(pointer: NonNull<u8>, factory: impl FnOnce() -> F) -> WorksheetRevisionFuture<S> {")
s=patch(s,"let erased:Box<dyn Future<Output=WorksheetRevisionOutput>+Send>=concrete;",
    "let erased: Box<dyn Future<Output = WorksheetRevisionOutput<S>> + Send> = concrete;")
s=patch(s,"type SourceSlot=Option<OriginalWorksheetRead>;","type SourceSlot<S> = Option<S>;")
for name in ("WorksheetFutureCandidate","WorksheetFutureBirth"):
    s=patch(s,f"pub struct {name}{{",f"pub struct {name}<S: WorksheetRevisionSource = OriginalWorksheetRead> {{")
for signature in ("Drop for WorksheetFutureCandidate","Send for WorksheetFutureBirth","Default for WorksheetFutureBirth","Drop for WorksheetFutureBirth","WorksheetFutureBirth"):
    s=patch(s,f"impl {signature}{{",f"impl<S: WorksheetRevisionSource> {signature}<S> {{")
s=s.replace("Option<WorksheetRevisionFuture>", "Option<WorksheetRevisionFuture<S>>")
s=s.replace("Option<WorksheetFutureCandidate>", "Option<WorksheetFutureCandidate<S>>")
s=s.replace("source:&SourceSlot", "source:&SourceSlot<S>").replace("source:&mut SourceSlot", "source:&mut SourceSlot<S>").replace("size_of::<SourceSlot>()", "size_of::<SourceSlot<S>>()")
s=patch(s,"future_layout(revision::run)", "future_layout(revision::run::<S>)")
s=patch(s,"source:&OriginalWorksheetRead","source:&S")
s=patch(s,"source.matches_turn(cx)&&source.matches(generation,revision,owner)","source.revision_issued_by(generation, revision, owner, cx)")
s=patch(s,"self.lease==source.lease()","self.lease==source.revision_lease()")
s=patch(s,"!source_ref.matches_turn(cx)||!source_ref.matches(generation,revision,owner)","!source_ref.revision_issued_by(generation, revision, owner, cx)")
s=patch(s,"source_ref.lease()","source_ref.revision_lease()")
s=patch(s,"    pub fn allocate(", "    fn allocate_inner(")
s=patch(s,"    pub fn publish(", "    fn publish_inner(")
for action in ("allocate", "publish"):
    s+=f"""
impl WorksheetFutureBirth<OriginalWorksheetRead> {{
    /// 🧵 Funds the worksheet revision for the command's original Store read.
    pub fn {action}(
        &mut self, cursor: &mut CursorSlot, source: &mut SourceSlot<OriginalWorksheetRead>,
        control: &mut ControlSlot, generation: u64, revision: [u8; 32],
        owner: &Arc<XlsxSnapshot>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {{
        self.{action}_inner(cursor, source, control, generation, revision, owner, cx)
    }}
}}
"""
    s+=f"""
impl WorksheetFutureBirth<ReservedWorksheetRevisionSource> {{
    /// 🎟 Funds the reserved revision while the request retains its original Store read.
    pub fn {action}_borrowed(
        &mut self, cursor: &mut CursorSlot, source: &mut SourceSlot<ReservedWorksheetRevisionSource>,
        control: &mut ControlSlot, read: WorksheetReadView<'_>, issuer: (u64, [u8; 32], &Arc<XlsxSnapshot>),
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {{
        if self.is_published() {{ return Ok(true); }}
        if !source.as_ref().is_some_and(|source| source.matches_active(read, cx)) {{
            return Err(ValueError::invariant("worksheet future reserved read changed").into());
        }}
        let (generation, revision, owner) = issuer;
        self.{action}_inner(cursor, source, control, generation, revision, owner, cx)
    }}
}}
"""
s=s.replace("        if self.is_published() { return Ok(true); }\n        if !source.as_ref()", "        if !source.as_ref()", 1)
s=patch(s,"        if self.is_published() { return Ok(true); }", '''        if self.is_published() {
            let (generation, revision, owner) = issuer;
            if cx.original_retirement_active() || !read.private_preparation
                || self.binding != Some(read.binding) || !read.binding.matches(cx)
                || self.lease != read.lease || self.generation != generation || self.revision != revision
                || read.generation != generation || read.revision != revision
                || self.owner != Arc::as_ptr(owner) as usize
                || !read.retained_scratch_read().is_ok_and(|issued| std::ptr::eq(issued.get(), owner.as_ref()))
            {
                return Err(ValueError::invariant("published worksheet future reserved read changed").into());
            }
            return Ok(true);
        }''')
stage("future-birth.rs",s,base)
base=up/"session.rs"
s=patch(base.read_text(), "WorksheetFutureBirth::output_demand()", "WorksheetFutureBirth::<OriginalWorksheetRead>::output_demand()")
stage("session.rs",s,base)

with (out/"manifest.json").open("x") as f: json.dump(entries,f,ensure_ascii=False,indent=2)
print(out)
