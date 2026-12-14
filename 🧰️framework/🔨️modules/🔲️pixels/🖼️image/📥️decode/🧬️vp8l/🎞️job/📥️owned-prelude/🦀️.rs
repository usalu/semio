//! 📥️ Funded owned encoded-source prelude for normal image admission.
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
use super::{PreludeState,WebpPreludeJob,WebpPreludeError,OwnedWebpPreludeResult};

pub struct OwnedPreludeTurn{pub progress:RetainedCloneProgress,pub outcome:Option<Result<OwnedWebpPreludeResult,WebpPreludeError>>}
/// 🧵️ Owns the exact encoded bytes and stores only offset-based prelude state.
pub struct OwnedWebpPrelude{source:Vec<u8>,state:PreludeState}
impl OwnedWebpPrelude{
    /// 🎟️ Moves the normal image owner's encoded source without copying its payload.
    pub fn admit(input:&mut Option<Vec<u8>>,maximum_pixels:u64,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,WebpPreludeError>,ValueError>{
        if cancelled{return Ok(Err(WebpPreludeError::Cancelled));}if input.is_none(){return Ok(Err(WebpPreludeError::MissingSource));}if maximum_pixels==0{return Ok(Err(WebpPreludeError::Header(crate::Vp8lHeaderError::PixelLimit)));}
        let bytes=size_of::<Option<Vec<u8>>>()+size_of::<Self>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        let owner=Self{source:input.take().expect("encoded source"),state:PreludeState::initial(maximum_pixels)};Ok(Ok(Some((owner,RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn outcome(&self)->Option<Result<OwnedWebpPreludeResult,WebpPreludeError>>{self.state.outcome()}
    pub fn frontier(&self)->(u8,usize){self.state.bind(&self.source).frontier()}
    /// ▶️ Pays one transient borrowed prelude turn and saves only offset-based state.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<OwnedPreludeTurn>,WebpPreludeError>,ValueError>{
        if cancelled{return Ok(Err(WebpPreludeError::Cancelled));}if self.outcome().is_some(){return Ok(Ok(None));}
        let own=2*size_of::<PreludeState>();let bytes=own+size_of::<WebpPreludeJob<'_>>()+256;let grant=effect.grant();if grant.maximum_items<3||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<6||!effect.performed(1)?{return Ok(Ok(None));}
        let mut cursor=self.state.bind(&self.source);let turn=match cursor.advance(false,effect)?{Ok(Some(turn))=>turn,Ok(None)=>return Err(ValueError::invariant("funded owned prelude stalled")),Err(error)=>return Ok(Err(error))};
        let state=PreludeState::capture(&cursor);let mut progress=turn.progress;progress.copied_items+=1;progress.copied_bytes+=own;self.state=state;Ok(Ok(Some(OwnedPreludeTurn{progress,outcome:self.state.outcome()})))
    }
    pub(crate) fn retirement_empty(&self)->bool{self.source.capacity()==0}
    pub(crate) fn retirement_demand(&self)->crate::job::retire_one::Quote{crate::job::retire_one::vector(&self.source)}
    pub(crate) fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{crate::job::retire_one::release_vec(&mut self.source,effect)}
    /// 📤️ Returns the exact original bytes, abandoning any unfinished prelude.
    pub fn take_source(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Vec<u8>,RetainedCloneProgress)>,WebpPreludeError>,ValueError>{
        if cancelled{return Ok(Err(WebpPreludeError::Cancelled));}if input.is_none(){return Ok(Err(WebpPreludeError::MissingSource));}
        let bytes=size_of::<Option<Self>>()+size_of::<Vec<u8>>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        let Self{source,..}=input.take().expect("owned source");Ok(Ok(Some((source,RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
}
