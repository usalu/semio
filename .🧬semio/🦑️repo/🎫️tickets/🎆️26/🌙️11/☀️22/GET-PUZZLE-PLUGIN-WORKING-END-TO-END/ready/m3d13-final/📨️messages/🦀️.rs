//! 📨️ Type-neutral message declarations and the cursor over them: what one leaf says per outcome, which messages a decision owes in the cold order, and the fixed selection declarations.
use protocol::{RetainedDiagnosticPart as P,RetainedDiagnosticSpec as Spec};
use semio_framework_diagnostic::Severity;

/// 🏷️ Reads one id of the command as text.
pub(crate) type Src<M>=fn(&M)->&str;

/// 💬️ One message of a leaf: its declaration and the command ids that fill its slots in order.
pub(crate) struct Msg<M:'static>{pub spec:Spec,pub srcs:&'static [Src<M>]}
impl<M> Clone for Msg<M>{fn clone(&self)->Self{*self}}
impl<M> Copy for Msg<M>{}

impl<M> Msg<M>{
    /// 🧾️ A static text whose slots are the row targets.
    pub const fn fixed(level:Severity,code:&'static str,text:&'static str,srcs:&'static [Src<M>])->Self{Self{spec:Spec::fixed(level,code,text),srcs}}
    /// 🧩️ Parts over the slots.
    pub const fn parts(level:Severity,code:&'static str,parts:&[P],srcs:&'static [Src<M>])->Self{Self{spec:Spec::with_parts(level,code,parts),srcs}}
    /// 🔎️ `<noun> "<id>" not found` naming the first slot.
    pub const fn missing(noun:&'static str,srcs:&'static [Src<M>])->Self{Self::parts(Severity::Error,"mutation.target-missing",&[P::Text(noun),P::Text(" \""),P::Target(0),P::Text("\" not found")],srcs)}
    /// 🔎️ `Vortex "<v>" not found on object "<o>".` with the vortex as the only target.
    pub const fn vortex_missing(srcs:&'static [Src<M>])->Self{Self::parts(Severity::Error,"mutation.target-missing",&[P::Text("Vortex \""),P::Target(0),P::Text("\" not found on object \""),P::Detail(1),P::Text("\".")],srcs)}
    /// 🟰️ The no-change warning.
    pub const fn same(srcs:&'static [Src<M>])->Self{Self::fixed(Severity::Warning,"mutation.no-op","no changes to apply",srcs)}
    /// 🆔️ `<noun> already exists` as a fatal duplicate.
    pub const fn exists(noun:&'static str,srcs:&'static [Src<M>])->Self{Self::parts(Severity::Fatal,"mutation.duplicate-id",&[P::Text(noun),P::Text(" already exists")],srcs)}
}

/// 💬️ The messages one leaf owes per outcome.
pub(crate) struct Msgs<M:'static>{pub missing:Option<Msg<M>>,pub second:Option<Msg<M>>,pub same:Option<Msg<M>>,pub duplicate:Option<Msg<M>>,pub invariant:Option<Msg<M>>}
impl<M> Msgs<M>{
    /// ∅️ A leaf that owes nothing.
    pub const fn none()->Self{Self{missing:None,second:None,same:None,duplicate:None,invariant:None}}
}

pub(crate) const ROW:u8=0;pub(crate) const NOT_FINITE:u8=1;pub(crate) const EMPTY:u8=2;pub(crate) const DUPLICATE:u8=3;pub(crate) const UNKNOWN:u8=4;
pub(crate) const PARTIAL_MISSING:u8=5;pub(crate) const PARTIAL_LOCKED:u8=6;pub(crate) const CASCADE:u8=7;pub(crate) const NO_CHANGE:u8=8;

/// 📜️ The messages a decision owes, in the cold order, with a cursor over them.
#[derive(Default,Clone,Copy)]
pub(crate) struct Plan{kinds:[u8;4],len:u8,at:u8}
impl Plan{
    /// ➕️ Appends one message kind.
    pub fn push(&mut self,kind:u8){self.kinds[self.len as usize]=kind;self.len+=1}
    /// 🔢️ How many messages are owed.
    pub fn len(&self)->usize{self.len as usize}
    /// 👉️ The kind at the cursor, absent when all are done.
    pub fn current(&self)->Option<u8>{(self.at<self.len).then(||self.kinds[self.at as usize])}
    /// ⏭️ Moves the cursor on.
    pub fn advance(&mut self){self.at+=1}
}

/// 🧾️ No target is named.
pub(crate) const EMPTY_SPEC:Spec=Spec::fixed(Severity::Fatal,"mutation.invariant","targets must name at least one id");
/// 🧾️ A repeated payload id.
pub(crate) const DUPLICATE_SPEC:Spec=Spec::with_parts(Severity::Fatal,"mutation.invariant",&[P::Text("targets must not repeat \""),P::Detail(0),P::Text("\"")]);
/// 🧾️ No target is selectable.
pub(crate) const UNKNOWN_SPEC:Spec=Spec::with_parts(Severity::Error,"mutation.target-missing",&[P::Text("none of the "),P::Detail(0),P::Text(" target(s) is an unlocked object or target volume")]);
/// 🧾️ Targets skipped because they are not in the scene.
pub(crate) const PARTIAL_MISSING_SPEC:Spec=Spec::with_parts(Severity::Warning,"mutation.partial",&[P::ListCount,P::Text(" of "),P::TotalCount,P::Text(" target(s) skipped (not in this scene): "),P::ListJoined]);
/// 🧾️ Targets skipped because they are locked.
pub(crate) const PARTIAL_LOCKED_SPEC:Spec=Spec::with_parts(Severity::Warning,"mutation.partial",&[P::ListCount,P::Text(" of "),P::TotalCount,P::Text(" target(s) skipped (locked): "),P::ListJoined]);
/// 🧾️ Followers and re-derived attractions.
pub(crate) const CASCADE_SPEC:Spec=Spec::with_parts(Severity::Info,"mutation.cascade",&[P::Detail(0),P::Text(" attracted object(s) followed, "),P::Detail(1),P::Text(" attraction(s) re-derived")]);
/// 🧾️ Nothing changes.
pub(crate) const NO_CHANGE_SPEC:Spec=Spec::fixed(Severity::Warning,"mutation.no-op","no changes to apply");
