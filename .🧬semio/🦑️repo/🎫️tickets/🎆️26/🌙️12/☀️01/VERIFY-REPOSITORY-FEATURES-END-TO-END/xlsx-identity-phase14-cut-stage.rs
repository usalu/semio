//! 🧷 Exclusive worksheet identity phase-14 cut; staged integration contract.
use super::{XmlNode, RevisionHashStream, future::{poll_original_revision_seeded_guarded, RevisionPollTurn}};
use std::sync::{Arc, Mutex};

/// 🔐 Supplies the original source lease and the owner selected by preceding phases.
pub trait CutSource: Send + Sync {
    type Key: Copy + Eq + Send;
    fn key(&self) -> Self::Key;
    fn current(&self) -> bool;
    fn worksheet_root(&self, part: usize) -> Option<&XmlNode>;
}

/// 🧭 A phase cursor exclusively owned from phase zero by the cut gate.
pub trait CutIdentity {
    fn phase(&self) -> u8;
    fn part_and_data(&self) -> Option<(usize, usize)>;
    fn take_stream(&mut self) -> RevisionHashStream;
    fn install_stream_and_continue(&mut self, stream: RevisionHashStream);
}

/// 🎛️ Dispatches only the concrete identity implementation's own bounded advance.
pub trait CutDispatch<S>: CutIdentity {
    type Turn<'a>;
    type Output;
    fn dispatch(&mut self, source:&S, turn:Self::Turn<'_>)->Self::Output;
}

/// 🚪 Holds the cursor privately so only a witnessed 13-to-14 transition permits a cut.
pub struct IdentityGate<I, K> { identity: I, key: K, ready: bool, failed: bool }
impl<I: CutIdentity, K: Copy + Eq> IdentityGate<I, K> {
    pub fn new<S: CutSource<Key=K>>(identity: I, source: &S) -> Result<Self, &'static str> {
        if identity.phase() != 0 || !source.current() { return Err("untrusted identity start"); }
        Ok(Self { identity, key: source.key(), ready: false, failed: false })
    }
    pub fn advance<S: CutSource<Key=K>>(&mut self, source: &S, turn: <I as CutDispatch<S>>::Turn<'_>) -> Result<<I as CutDispatch<S>>::Output, &'static str> where I: CutDispatch<S> {
        if self.ready || self.failed || !source.current() || source.key()!=self.key { return Err("identity source or phase changed"); }
        let before=self.identity.phase();
        let result=self.identity.dispatch(source, turn);
        let after=self.identity.phase();
        if after == 14 {
            if before != 13 { self.failed=true; return Err("unwitnessed phase 14"); }
            self.ready=true;
        }
        Ok(result)
    }
    pub fn begin<S: CutSource<Key=K>>(mut self, source:S, path:Arc<[usize]>, turns:Arc<Mutex<RevisionPollTurn>>) -> Result<CutFlight<I,S>, (Self,S)> {
        let Some((part,index))=self.identity.part_and_data() else { return Err((self,source)); };
        if !self.ready || self.failed || self.identity.phase()!=14 || !source.current() || source.key()!=self.key || path.as_ref()!=[index] || source.worksheet_root(part).is_none() { return Err((self,source)); }
        let seed=self.identity.take_stream(); self.ready=false;
        Ok(CutFlight { gate:self, source, path, seed, part, turns })
    }
    pub fn into_identity(self)->Result<I,Self> { if self.ready || self.failed { Err(self) } else { Ok(self.identity) } }
}

/// 🛫 Owns the gate and original source for the entire nested XML traversal.
pub struct CutFlight<I:CutIdentity,S:CutSource> { gate:IdentityGate<I,S::Key>, source:S, path:Arc<[usize]>, seed:RevisionHashStream, part:usize, turns:Arc<Mutex<RevisionPollTurn>> }
impl<I:CutIdentity,S:CutSource> CutFlight<I,S> {
    pub async fn run(self)->CutReturn<I,S> {
        let Self{gate,source,path,seed,part,turns}=self;
        let (source,path,result)=poll_original_revision_seeded_guarded(source,move |s|s.worksheet_root(part),path,seed,turns,|s|s.current()).await;
        CutReturn{gate,source,path,result}
    }
}

/// 📬 Keeps the result sealed until the host admits and validates its handoff turn.
pub struct CutReturn<I:CutIdentity,S:CutSource> { gate:IdentityGate<I,S::Key>, source:S, path:Arc<[usize]>, result:Result<RevisionHashStream,&'static str> }
impl<I:CutIdentity,S:CutSource> CutReturn<I,S> {
    /// 🔎 Revalidates the held source and phase without exposing the stream.
    pub fn can_finish(&self, fresh:impl FnOnce(&S)->bool)->bool {
        self.source.current() && self.source.key()==self.gate.key && fresh(&self.source) && self.gate.identity.phase()==14 && self.result.is_ok()
    }
    /// 📦 Returns all owned components to a funded retirement path.
    pub fn abandon(mut self)->(IdentityGate<I,S::Key>,S,Arc<[usize]>,Result<RevisionHashStream,&'static str>) {
        self.gate.failed=true;
        (self.gate,self.source,self.path,self.result)
    }
    pub fn finish(mut self, admitted:bool, fresh:impl FnOnce(&S)->bool)->Result<(IdentityGate<I,S::Key>,S,Arc<[usize]>),Self> {
        if !admitted || !self.can_finish(fresh) { return Err(self); }
        let stream=self.result.ok().expect("validated cut result");
        self.gate.identity.install_stream_and_continue(stream);
        Ok((self.gate,self.source,self.path))
    }
}
