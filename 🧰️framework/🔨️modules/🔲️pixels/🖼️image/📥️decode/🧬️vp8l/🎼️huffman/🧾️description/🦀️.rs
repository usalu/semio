//! 🧾️ Funded VP8L Huffman descriptions with movable, reference-free phase state.
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
use super::{Vp8lHuffman,HuffmanError,HuffmanBuildStatus,dispatch::{PrefixDispatchCursor,PrefixDispatchState,PrefixKind,DispatchError},simple::{SimpleCodeCursor,SimpleCodeState,SimpleCodeError,SimpleRosterWriter,SimpleRosterState},normal::{NormalPreludeCursor,NormalPreludeState,NormalPreludeError,roster::{NormalRosterCursor,NormalRosterError,NormalRosterState}}};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DescriptionError{Cancelled,Bounds,Dispatch(DispatchError),Simple(SimpleCodeError),Prelude(NormalPreludeError),Roster(NormalRosterError),Huffman(HuffmanError),NotReady}
pub struct DescriptionTurn{pub progress:RetainedCloneProgress,pub outcome:Option<Result<usize,DescriptionError>>}
enum Phase{DispatchStart,Dispatch(PrefixDispatchState),SimpleStart,Simple(SimpleCodeState),SimpleWriterStart(super::simple::SimpleCode),SimpleWriter(SimpleRosterState),NormalStart,Normal(NormalPreludeState),MetaStart,MetaBuild,RosterStart,Roster(NormalRosterState),MetaRetire,TreeStart,TreeBuild,Done}
struct DescriptionState{source_len:usize,alphabet:usize,end:usize,next:usize,max_tokens:usize,meta_lengths:[u8;19],meta:Option<Vp8lHuffman<'static>>,tree:Option<Vp8lHuffman<'static>>,phase:Phase,outcome:Option<Result<usize,DescriptionError>>}
impl DescriptionState{
    fn valid(source:&[u8],start:usize,end:usize,roster:&[u8])->bool{start<=end&&source.len().checked_mul(8).is_some_and(|n|end<=n)&&!roster.is_empty()&&roster.len()<=super::VP8L_MAX_SYMBOLS}
    fn new(source:&[u8],start:usize,end:usize,roster:&[u8])->Self{Self{source_len:source.len(),alphabet:roster.len(),end,next:start,max_tokens:0,meta_lengths:[0;19],meta:None,tree:None,phase:Phase::DispatchStart,outcome:None}}
    fn frontier(&self,source:&[u8])->usize{match &self.phase{Phase::Dispatch(c)=>c.bind(source).position_bits(),Phase::Simple(c)=>c.bind(source).position_bits(),Phase::Normal(c)=>c.bind(source).position_bits(),_=>self.next}}
    fn demand(&self)->(usize,usize,u64){let table=size_of::<Vp8lHuffman<'static>>();if matches!(&self.phase,Phase::MetaStart|Phase::MetaRetire|Phase::TreeStart){(2,table+512,table as u64+1)}else{(2,1024,(size_of::<NormalPreludeCursor<'_>>() as u64+5).max(5))}}
    /// ▶️ Pays one child admission, bounded parser turn, build turn or retirement.
    fn advance(&mut self,source:&[u8],roster:&mut [u8],cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<DescriptionTurn>,DescriptionError>,ValueError>{
        if cancelled{return Ok(Err(DescriptionError::Cancelled));}if self.outcome.is_some(){return Ok(Ok(None));}if source.len()!=self.source_len||roster.len()!=self.alphabet{return Ok(Err(DescriptionError::Bounds));}
        let table_bytes=size_of::<Vp8lHuffman<'static>>();let meta_start=matches!(&self.phase,Phase::MetaStart);let meta_build=matches!(&self.phase,Phase::MetaBuild);let (_,bytes,work)=self.demand();let grant=effect.grant();
        if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<work||!effect.performed(1)?{return Ok(Ok(None));}
        let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:256,..Default::default()};let mut next_phase=None;let mut result=None;
        macro_rules! paid {($p:expr)=>{{let p=$p;progress.copied_items+=p.copied_items;progress.copied_bytes+=p.copied_bytes;}}}
        match &mut self.phase{
            Phase::DispatchStart=>match PrefixDispatchCursor::admit(source,self.next,self.end,false,effect)?{Ok(Some((cursor,p)))=>{paid!(p);next_phase=Some(Phase::Dispatch(PrefixDispatchState::capture(&cursor)));},Ok(None)=>return Err(ValueError::invariant("funded prefix dispatch admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Dispatch(e)))},
            Phase::Dispatch(state)=>{let mut cursor=state.bind(source);match cursor.advance(false,effect)?{Ok(Some(turn))=>{paid!(turn.progress);match turn.outcome{Ok(value)=>{self.next=value.next_bit;next_phase=Some(match value.kind{PrefixKind::Simple=>Phase::SimpleStart,PrefixKind::Normal=>Phase::NormalStart});},Err(e)=>result=Some(Err(DescriptionError::Dispatch(e)))}},Ok(None)=>return Err(ValueError::invariant("funded prefix dispatch stalled")),Err(e)=>result=Some(Err(DescriptionError::Dispatch(e)))}},
            Phase::SimpleStart=>match SimpleCodeCursor::admit(source,self.next,self.end,roster.len() as u16,false,effect)?{Ok(Some((cursor,p)))=>{paid!(p);next_phase=Some(Phase::Simple(SimpleCodeState::capture(&cursor)));},Ok(None)=>return Err(ValueError::invariant("funded simple admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Simple(e)))},
            Phase::Simple(state)=>{let mut cursor=state.bind(source);match cursor.advance(false,effect)?{Ok(Some(turn))=>{paid!(turn.progress);if let Some(outcome)=turn.outcome{match outcome{Ok(code)=>{self.next=cursor.position_bits();next_phase=Some(Phase::SimpleWriterStart(code));},Err(e)=>result=Some(Err(DescriptionError::Simple(e)))}}else{*state=SimpleCodeState::capture(&cursor);}},Ok(None)=>return Err(ValueError::invariant("funded simple turn stalled")),Err(e)=>result=Some(Err(DescriptionError::Simple(e)))}},
            Phase::SimpleWriterStart(code)=>match SimpleRosterWriter::admit(roster,*code,false,effect)?{Ok(Some((cursor,p)))=>{paid!(p);next_phase=Some(Phase::SimpleWriter(SimpleRosterState::capture(&cursor)));},Ok(None)=>return Err(ValueError::invariant("funded simple roster admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Simple(e)))},
            Phase::SimpleWriter(state)=>{let mut cursor=state.bind(roster);match cursor.advance(false,effect)?{Ok(Some(p))=>{paid!(p);if cursor.complete(){next_phase=Some(Phase::TreeStart);}else{*state=SimpleRosterState::capture(&cursor);}},Ok(None)=>return Err(ValueError::invariant("funded simple roster stalled")),Err(e)=>result=Some(Err(DescriptionError::Simple(e)))}},
            Phase::NormalStart=>match NormalPreludeCursor::admit(source,self.next,self.end,roster.len() as u16,false,effect)?{Ok(Some((cursor,p)))=>{paid!(p);next_phase=Some(Phase::Normal(NormalPreludeState::capture(&cursor)));},Ok(None)=>return Err(ValueError::invariant("funded normal admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Prelude(e)))},
            Phase::Normal(state)=>{let mut cursor=state.bind(source);match cursor.advance(false,effect)?{Ok(Some(turn))=>{paid!(turn.progress);if let Some(outcome)=turn.outcome{match outcome{Ok(value)=>{self.meta_lengths=*cursor.meta_lengths().expect("complete normal prelude");self.next=value.end_bit;self.max_tokens=usize::from(value.max_symbol);next_phase=Some(Phase::MetaStart);},Err(e)=>result=Some(Err(DescriptionError::Prelude(e)))}}else{*state=NormalPreludeState::capture(&cursor);}},Ok(None)=>return Err(ValueError::invariant("funded normal turn stalled")),Err(e)=>result=Some(Err(DescriptionError::Prelude(e)))}},
            Phase::MetaStart|Phase::TreeStart=>{let meta=meta_start;let alphabet=if meta{19}else{roster.len()};match Vp8lHuffman::admit_unbound(alphabet,false,effect)?{Ok(Some((table,p)))=>{paid!(p);if meta{self.meta=Some(table);next_phase=Some(Phase::MetaBuild);}else{self.tree=Some(table);next_phase=Some(Phase::TreeBuild);}},Ok(None)=>return Err(ValueError::invariant("funded table admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Huffman(e)))}},
            Phase::MetaBuild|Phase::TreeBuild=>{let meta=meta_build;let table=if meta{self.meta.as_mut().expect("meta builder")}else{self.tree.as_mut().expect("table builder")};let lengths=if meta{&self.meta_lengths[..]}else{&roster[..]};match table.advance_using(lengths,false,effect)?{Ok(Some(turn))=>{paid!(turn.progress);match turn.status{HuffmanBuildStatus::Progress=>{},HuffmanBuildStatus::Ready=>if meta{next_phase=Some(Phase::RosterStart);}else{result=Some(Ok(self.next));},HuffmanBuildStatus::Invalid(e)=>result=Some(Err(DescriptionError::Huffman(e)))}},Ok(None)=>return Err(ValueError::invariant("funded table build stalled")),Err(e)=>result=Some(Err(DescriptionError::Huffman(e)))}},
            Phase::RosterStart=>match NormalRosterCursor::admit(source,self.next,self.end,self.meta.as_ref().expect("ready meta table"),roster,self.max_tokens,false,effect)?{Ok(Some((cursor,p)))=>{paid!(p);next_phase=Some(Phase::Roster(NormalRosterState::capture(&cursor)));},Ok(None)=>return Err(ValueError::invariant("funded normal roster admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Roster(e)))},
            Phase::Roster(state)=>{let mut cursor=state.bind(source,self.meta.as_ref().expect("ready meta table"),roster);match cursor.advance(false,effect)?{Ok(Some(turn))=>{paid!(turn.progress);if let Some(outcome)=turn.outcome{match outcome{Ok(summary)=>{self.next=summary.end_bit;next_phase=Some(Phase::MetaRetire);},Err(e)=>result=Some(Err(DescriptionError::Roster(e)))}}else{*state=NormalRosterState::capture(&cursor);}},Ok(None)=>return Err(ValueError::invariant("funded normal roster stalled")),Err(e)=>result=Some(Err(DescriptionError::Roster(e)))}},
            Phase::MetaRetire=>{if !effect.performed(table_bytes as u64)?{return Err(ValueError::invariant("funded meta retirement stalled"));}self.meta.take();progress.copied_items+=1;progress.copied_bytes+=table_bytes;next_phase=Some(Phase::TreeStart);},
            Phase::Done=>unreachable!(),
        }
        if let Some(phase)=next_phase{self.phase=phase;}if let Some(value)=result{self.outcome=Some(value);self.phase=Phase::Done;}
        Ok(Ok(Some(DescriptionTurn{progress,outcome:self.outcome})))
    }
    fn paged_depth<const N: usize>(&self, source: &semio_framework_value::paged::PagedBytes<N>) -> Result<usize, ValueError> {
        let position = match &self.phase { Phase::Dispatch(state) => Some(state.position_bits()), Phase::Simple(state) => Some(state.position_bits()), Phase::Normal(state) => Some(state.position_bits()), Phase::Roster(state) => Some(state.position_bits()), _ => None };
        match position { Some(bit) if bit < self.end => Ok(source.byte_read_depth(bit / 8)?.max(1)), _ => Ok(1) }
    }
    fn paged_work<const N: usize>(&self, source: &semio_framework_value::paged::PagedBytes<N>) -> Result<u64, ValueError> {
        let child = match &self.phase {
            Phase::Dispatch(state) => super::dispatch::PagedPrefixDispatchCursor::restore(source,*state).work_demand()?,
            Phase::Simple(state) => super::simple::PagedSimpleCodeCursor::restore(source,*state).work_demand()?,
            Phase::Normal(state) => super::normal::PagedNormalPreludeCursor::restore(source,*state).work_demand()?,
            Phase::Roster(state) => state.paged_work_demand(source,self.meta.as_ref().expect("ready meta table"),self.alphabet)?,
            _ => 0,
        };
        Ok(self.demand().2.max(child.checked_add(1).ok_or_else(|| ValueError::invariant("paged VP8L description work overflow"))?))
    }
    fn advance_paged<const N: usize>(&mut self,source:&semio_framework_value::paged::PagedBytes<N>,roster:&mut [u8],cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<DescriptionTurn>,DescriptionError>,ValueError>{
        if cancelled{return Ok(Err(DescriptionError::Cancelled));}if self.outcome.is_some(){return Ok(Ok(None));}if source.len()!=self.source_len||roster.len()!=self.alphabet{return Ok(Err(DescriptionError::Bounds));}
        let table_bytes=size_of::<Vp8lHuffman<'static>>();let meta_start=matches!(&self.phase,Phase::MetaStart);let meta_build=matches!(&self.phase,Phase::MetaBuild);let (_,bytes,_)=self.demand();let work=self.paged_work(source)?;let depth=self.paged_depth(source)?;let grant=effect.grant();
        if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<depth||effect.remaining_work_units()?<work||!effect.performed(1)?{return Ok(Ok(None));}
        let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:256,..Default::default()};let mut next_phase=None;let mut result=None;
        macro_rules! paid {($p:expr)=>{{let p=$p;progress.copied_items+=p.copied_items;progress.copied_bytes+=p.copied_bytes;}}}
        match &mut self.phase{
            Phase::DispatchStart=>match super::dispatch::PagedPrefixDispatchCursor::admit(source,self.next,self.end,false,effect)?{Ok(Some((cursor,p)))=>{paid!(p);next_phase=Some(Phase::Dispatch(cursor.snapshot()));},Ok(None)=>return Err(ValueError::invariant("funded prefix dispatch admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Dispatch(e)))},
            Phase::Dispatch(state)=>{let mut cursor=super::dispatch::PagedPrefixDispatchCursor::restore(source,*state);match cursor.advance(false,effect)?{Ok(Some(turn))=>{paid!(turn.progress);match turn.outcome{Ok(value)=>{self.next=value.next_bit;next_phase=Some(match value.kind{PrefixKind::Simple=>Phase::SimpleStart,PrefixKind::Normal=>Phase::NormalStart});},Err(e)=>result=Some(Err(DescriptionError::Dispatch(e)))}},Ok(None)=>return Err(ValueError::invariant("funded prefix dispatch stalled")),Err(e)=>result=Some(Err(DescriptionError::Dispatch(e)))}},
            Phase::SimpleStart=>match super::simple::PagedSimpleCodeCursor::admit(source,self.next,self.end,roster.len() as u16,false,effect)?{Ok(Some((cursor,p)))=>{paid!(p);next_phase=Some(Phase::Simple(cursor.snapshot()));},Ok(None)=>return Err(ValueError::invariant("funded simple admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Simple(e)))},
            Phase::Simple(state)=>{let mut cursor=super::simple::PagedSimpleCodeCursor::restore(source,*state);match cursor.advance(false,effect)?{Ok(Some(turn))=>{paid!(turn.progress);if let Some(outcome)=turn.outcome{match outcome{Ok(code)=>{self.next=cursor.position_bits();next_phase=Some(Phase::SimpleWriterStart(code));},Err(e)=>result=Some(Err(DescriptionError::Simple(e)))}}else{*state=cursor.snapshot();}},Ok(None)=>return Err(ValueError::invariant("funded simple turn stalled")),Err(e)=>result=Some(Err(DescriptionError::Simple(e)))}},
            Phase::SimpleWriterStart(code)=>match SimpleRosterWriter::admit(roster,*code,false,effect)?{Ok(Some((cursor,p)))=>{paid!(p);next_phase=Some(Phase::SimpleWriter(SimpleRosterState::capture(&cursor)));},Ok(None)=>return Err(ValueError::invariant("funded simple roster admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Simple(e)))},
            Phase::SimpleWriter(state)=>{let mut cursor=state.bind(roster);match cursor.advance(false,effect)?{Ok(Some(p))=>{paid!(p);if cursor.complete(){next_phase=Some(Phase::TreeStart);}else{*state=SimpleRosterState::capture(&cursor);}},Ok(None)=>return Err(ValueError::invariant("funded simple roster stalled")),Err(e)=>result=Some(Err(DescriptionError::Simple(e)))}},
            Phase::NormalStart=>match super::normal::PagedNormalPreludeCursor::admit(source,self.next,self.end,roster.len() as u16,false,effect)?{Ok(Some((cursor,p)))=>{paid!(p);next_phase=Some(Phase::Normal(cursor.snapshot()));},Ok(None)=>return Err(ValueError::invariant("funded normal admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Prelude(e)))},
            Phase::Normal(state)=>{let mut cursor=super::normal::PagedNormalPreludeCursor::restore(source,*state);match cursor.advance(false,effect)?{Ok(Some(turn))=>{paid!(turn.progress);if let Some(outcome)=turn.outcome{match outcome{Ok(value)=>{self.meta_lengths=*cursor.meta_lengths().expect("complete normal prelude");self.next=value.end_bit;self.max_tokens=usize::from(value.max_symbol);next_phase=Some(Phase::MetaStart);},Err(e)=>result=Some(Err(DescriptionError::Prelude(e)))}}else{*state=cursor.snapshot();}},Ok(None)=>return Err(ValueError::invariant("funded normal turn stalled")),Err(e)=>result=Some(Err(DescriptionError::Prelude(e)))}},
            Phase::MetaStart|Phase::TreeStart=>{let meta=meta_start;let alphabet=if meta{19}else{roster.len()};match Vp8lHuffman::admit_unbound(alphabet,false,effect)?{Ok(Some((table,p)))=>{paid!(p);if meta{self.meta=Some(table);next_phase=Some(Phase::MetaBuild);}else{self.tree=Some(table);next_phase=Some(Phase::TreeBuild);}},Ok(None)=>return Err(ValueError::invariant("funded table admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Huffman(e)))}},
            Phase::MetaBuild|Phase::TreeBuild=>{let meta=meta_build;let table=if meta{self.meta.as_mut().expect("meta builder")}else{self.tree.as_mut().expect("table builder")};let lengths=if meta{&self.meta_lengths[..]}else{&roster[..]};match table.advance_using(lengths,false,effect)?{Ok(Some(turn))=>{paid!(turn.progress);match turn.status{HuffmanBuildStatus::Progress=>{},HuffmanBuildStatus::Ready=>if meta{next_phase=Some(Phase::RosterStart);}else{result=Some(Ok(self.next));},HuffmanBuildStatus::Invalid(e)=>result=Some(Err(DescriptionError::Huffman(e)))}},Ok(None)=>return Err(ValueError::invariant("funded table build stalled")),Err(e)=>result=Some(Err(DescriptionError::Huffman(e)))}},
            Phase::RosterStart=>match super::normal::roster::PagedNormalRosterCursor::admit(source,self.next,self.end,self.meta.as_ref().expect("ready meta table"),roster,self.max_tokens,false,effect)?{Ok(Some((cursor,p)))=>{paid!(p);next_phase=Some(Phase::Roster(cursor.snapshot()));},Ok(None)=>return Err(ValueError::invariant("funded normal roster admission stalled")),Err(e)=>result=Some(Err(DescriptionError::Roster(e)))},
            Phase::Roster(state)=>{let mut cursor=super::normal::roster::PagedNormalRosterCursor::restore(source,self.meta.as_ref().expect("ready meta table"),roster,*state);match cursor.advance(false,effect)?{Ok(Some(turn))=>{paid!(turn.progress);if let Some(outcome)=turn.outcome{match outcome{Ok(summary)=>{self.next=summary.end_bit;next_phase=Some(Phase::MetaRetire);},Err(e)=>result=Some(Err(DescriptionError::Roster(e)))}}else{*state=cursor.snapshot();}},Ok(None)=>return Err(ValueError::invariant("funded normal roster stalled")),Err(e)=>result=Some(Err(DescriptionError::Roster(e)))}},
            Phase::MetaRetire=>{if !effect.performed(table_bytes as u64)?{return Err(ValueError::invariant("funded meta retirement stalled"));}self.meta.take();progress.copied_items+=1;progress.copied_bytes+=table_bytes;next_phase=Some(Phase::TreeStart);},
            Phase::Done=>unreachable!(),
        }
        if let Some(phase)=next_phase{self.phase=phase;}if let Some(value)=result{self.outcome=Some(value);self.phase=Phase::Done;}
        Ok(Ok(Some(DescriptionTurn{progress,outcome:self.outcome})))
    }

}
/// 🧵️ Holds one exact source, exclusive external roster and its owned build states.
pub struct HuffmanDescription<'s,'r>{source:&'s [u8],roster:&'r mut [u8],state:DescriptionState}
impl<'s,'r> HuffmanDescription<'s,'r>{
    /// 🎟️ Pins the source frontier and exact caller-owned roster without reading either.
    pub fn admit(source:&'s [u8],start:usize,end:usize,roster:&'r mut [u8],cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,DescriptionError>,ValueError>{
        if cancelled{return Ok(Err(DescriptionError::Cancelled));}if !DescriptionState::valid(source,start,end,roster){return Ok(Err(DescriptionError::Bounds));}let bytes=size_of::<Self>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}let state=DescriptionState::new(source,start,end,roster);Ok(Ok(Some((Self{source,roster,state},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn outcome(&self)->Option<Result<usize,DescriptionError>>{self.state.outcome}
    pub fn frontier(&self)->usize{self.state.frontier(self.source)}
    /// ▶️ Pays one bounded child turn against the pinned source and roster.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<DescriptionTurn>,DescriptionError>,ValueError>{self.state.advance(self.source,self.roster,cancelled,effect)}
    /// 📤️ Transfers a completed table and releases roster custody.
    pub fn finish(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<((Vp8lHuffman<'static>,usize),RetainedCloneProgress)>,DescriptionError>,ValueError>{
        if cancelled{return Ok(Err(DescriptionError::Cancelled));}let Some(Ok(next))=input.as_ref().and_then(|owner|owner.state.outcome) else{return Ok(Err(DescriptionError::NotReady));};let bytes=size_of::<Option<Self>>()+size_of::<Vp8lHuffman<'static>>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}let mut owner=input.take().expect("complete description");let table=owner.state.tree.take().expect("complete table");Ok(Ok(Some(((table,next),RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
    /// 🛑️ Pays disposal of an unfinished or failed owner and releases its external roster.
    pub fn abandon(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<RetainedCloneProgress>,DescriptionError>,ValueError>{
        if cancelled{return Ok(Err(DescriptionError::Cancelled));}if input.is_none(){return Ok(Err(DescriptionError::NotReady));}let bytes=size_of::<Option<Self>>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}input.take();Ok(Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))
    }
}
/// 🧵️ Holds the exact paged source and roster while sharing the canonical Huffman builder.
pub struct PagedHuffmanDescription<'s, 'r, const N: usize> { source: &'s semio_framework_value::paged::PagedBytes<N>, roster: &'r mut [u8], state: DescriptionState }
impl<'s, 'r, const N: usize> PagedHuffmanDescription<'s, 'r, N> {
    /// 🎟️ Binds the exact source and bounded roster without reading or moving them.
    pub fn admit(source: &'s semio_framework_value::paged::PagedBytes<N>, start: usize, end: usize, roster: &'r mut [u8], cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, DescriptionError>, ValueError> {
        if cancelled { return Ok(Err(DescriptionError::Cancelled)); }
        if start > end || source.len().checked_mul(8).is_none_or(|length| end > length) || roster.is_empty() || roster.len() > super::VP8L_MAX_SYMBOLS { return Ok(Err(DescriptionError::Bounds)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < bytes as u64 || !effect.performed(bytes as u64)? { return Ok(Ok(None)); }
        let state = DescriptionState { source_len: source.len(), alphabet: roster.len(), end, next: start, max_tokens: 0, meta_lengths: [0; 19], meta: None, tree: None, phase: Phase::DispatchStart, outcome: None };
        Ok(Ok(Some((Self { source, roster, state }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))))
    }
    pub fn outcome(&self) -> Option<Result<usize, DescriptionError>> { self.state.outcome }
    pub fn frontier(&self) -> usize { match &self.state.phase { Phase::Dispatch(s) => s.position_bits(), Phase::Simple(s) => s.position_bits(), Phase::Normal(s) => s.position_bits(), Phase::Roster(s) => s.position_bits(), _ => self.state.next } }
    /// 📏️ Quotes the next parser, table or original source-page turn.
    pub fn next_demand(&self) -> Result<(usize, usize, u64, usize), ValueError> { if self.state.outcome.is_some() { return Ok((0, 0, 0, 0)); } let (items, bytes, _) = self.state.demand(); Ok((items, bytes, self.state.paged_work(self.source)?, self.state.paged_depth(self.source)?)) }
    /// ▶️ Executes one funded transition over the exact paged source.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<DescriptionTurn>, DescriptionError>, ValueError> { self.state.advance_paged(self.source, self.roster, cancelled, effect) }
    /// 📤️ Donates the completed tree and returns its absolute source frontier.
    pub fn finish(input: &mut Option<Self>, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<((Vp8lHuffman<'static>, usize), RetainedCloneProgress)>, DescriptionError>, ValueError> {
        if cancelled { return Ok(Err(DescriptionError::Cancelled)); }
        let Some(Ok(next)) = input.as_ref().and_then(|owner| owner.state.outcome) else { return Ok(Err(DescriptionError::NotReady)); };
        let bytes = size_of::<Option<Self>>() + size_of::<Vp8lHuffman<'static>>(); let grant = effect.grant();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < bytes as u64 || !effect.performed(bytes as u64)? { return Ok(Ok(None)); }
        let mut owner = input.take().expect("completed paged description"); let tree = owner.state.tree.take().expect("completed paged tree");
        Ok(Ok(Some(((tree, next), RetainedCloneProgress { copied_items: 2, copied_bytes: bytes, ..Default::default() }))))
    }
    /// 🛑️ Pays disposal of an unfinished owner and returns roster custody.
    pub fn abandon(input: &mut Option<Self>, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<RetainedCloneProgress>, DescriptionError>, ValueError> {
        if cancelled { return Ok(Err(DescriptionError::Cancelled)); }
        if input.is_none() { return Ok(Err(DescriptionError::NotReady)); }
        let bytes = size_of::<Option<Self>>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < bytes as u64 || !effect.performed(bytes as u64)? { return Ok(Ok(None)); }
        input.take(); Ok(Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }
}

#[cfg(test)]
#[path = "🧪️paged-description.rs"]
mod paged_tests;

/// 📦️ A completed owned description returns the original buffers and its independent table.
pub struct OwnedDescriptionOutput{pub source:Vec<u8>,pub roster:Vec<u8>,pub table:Vp8lHuffman<'static>,pub next:usize}
/// 🔐️ Owns encoded bytes, roster storage and resumable description state without self-references.
pub struct OwnedHuffmanDescription{source:Vec<u8>,roster:Vec<u8>,payload_start:usize,payload_end:usize,state:DescriptionState}
impl OwnedHuffmanDescription{
    /// 🎟️ Moves the exact encoded source and roster after validating the bounded payload.
    pub fn admit(source:&mut Option<Vec<u8>>,roster:&mut Option<Vec<u8>>,payload_start:usize,payload_end:usize,start:usize,end:usize,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,DescriptionError>,ValueError>{
        if cancelled{return Ok(Err(DescriptionError::Cancelled));}let (Some(src),Some(dst))=(source.as_ref(),roster.as_ref()) else{return Ok(Err(DescriptionError::Bounds));};let Some(payload)=src.get(payload_start..payload_end) else{return Ok(Err(DescriptionError::Bounds));};if !DescriptionState::valid(payload,start,end,dst){return Ok(Err(DescriptionError::Bounds));}
        let bytes=size_of::<Self>()+2*size_of::<Option<Vec<u8>>>();let grant=effect.grant();if grant.maximum_items<3||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}let state=DescriptionState::new(payload,start,end,dst);let owner=Self{source:source.take().unwrap(),roster:roster.take().unwrap(),payload_start,payload_end,state};Ok(Ok(Some((owner,RetainedCloneProgress{copied_items:3,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn outcome(&self)->Option<Result<usize,DescriptionError>>{self.state.outcome}
    pub fn frontier(&self)->usize{self.state.frontier(&self.source[self.payload_start..self.payload_end])}
    pub fn next_demand(&self)->(usize,usize,u64){self.state.demand()}
    /// ▶️ Borrows the owned buffers for one bounded parser or table-build turn.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<DescriptionTurn>,DescriptionError>,ValueError>{self.state.advance(&self.source[self.payload_start..self.payload_end],&mut self.roster,cancelled,effect)}
    pub fn retirement_empty(&self)->bool{self.source.capacity()==0&&self.roster.capacity()==0}
    pub fn retirement_demand(&self)->crate::retire_one::Quote{if self.source.capacity()!=0{crate::retire_one::vector(&self.source)}else{crate::retire_one::vector(&self.roster)}}
    pub fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if self.source.capacity()!=0{crate::retire_one::release_vec(&mut self.source,effect)}else{crate::retire_one::release_vec(&mut self.roster,effect)}}
    /// 📤️ Transfers the completed table and both original buffers.
    pub fn finish(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(OwnedDescriptionOutput,RetainedCloneProgress)>,DescriptionError>,ValueError>{
        if cancelled{return Ok(Err(DescriptionError::Cancelled));}let Some(Ok(next))=input.as_ref().and_then(|owner|owner.state.outcome) else{return Ok(Err(DescriptionError::NotReady));};let bytes=size_of::<Option<Self>>()+size_of::<OwnedDescriptionOutput>();let grant=effect.grant();if grant.maximum_items<4||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}let mut owner=input.take().unwrap();let table=owner.state.tree.take().expect("complete table");Ok(Ok(Some((OwnedDescriptionOutput{source:owner.source,roster:owner.roster,table,next},RetainedCloneProgress{copied_items:4,copied_bytes:bytes,..Default::default()}))))
    }
    /// 🛑️ Returns the owned input buffers while paying disposal of an abandoned build state.
    pub fn abandon(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<((Vec<u8>,Vec<u8>),RetainedCloneProgress)>,DescriptionError>,ValueError>{
        if cancelled{return Ok(Err(DescriptionError::Cancelled));}if input.is_none(){return Ok(Err(DescriptionError::NotReady));}let bytes=size_of::<Option<Self>>()+2*size_of::<Vec<u8>>();let grant=effect.grant();if grant.maximum_items<3||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}let owner=input.take().unwrap();Ok(Ok(Some(((owner.source,owner.roster),RetainedCloneProgress{copied_items:3,copied_bytes:bytes,..Default::default()}))))
    }
}
