//! 🪪️ Matches one validated raster reference against a retained authorized roster.
use semio_plugin::plugin_app_close_prelude::semio_plugin_document_media::archive_root_index::{Root,RootIndex};
use semio_framework_job::OriginalSourceTurnIdentity;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError,ValueRefusalKind};

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum ClipboardRasterMatch { Pending, Found, Absent }

pub struct ClipboardRasterLookup { source:OriginalSourceTurnIdentity, roster:usize, count:usize, root:Root, index:usize, result:ClipboardRasterMatch }

impl ClipboardRasterLookup {
    pub fn new(source:OriginalSourceTurnIdentity,roster:&RootIndex,root:Root)->Result<Self,ValueError>{if !roster.is_sealed(){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"clipboard roster is not sealed"));}Ok(Self{source,roster:roster as *const RootIndex as usize,count:roster.len(),root,index:0,result:ClipboardRasterMatch::Pending})}
    pub fn result(&self)->ClipboardRasterMatch{self.result}
    pub fn step(&mut self,roster:&RootIndex,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
        if effect.work_source_turn().is_none_or(|source|source.issuer()!=self.source.issuer()){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"clipboard roster original Source changed"));}
        if !roster.is_sealed()||roster as *const RootIndex as usize!=self.roster||roster.len()!=self.count{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"clipboard roster owner changed"));}
        if self.result!=ClipboardRasterMatch::Pending{return Ok(Default::default());}
        if self.index==roster.len(){let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<std::mem::size_of::<ClipboardRasterMatch>()||!effect.performed(1)?{return Ok(Default::default());}self.result=ClipboardRasterMatch::Absent;return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<ClipboardRasterMatch>(),..Default::default()});}
        let bytes=std::mem::size_of::<usize>()+std::mem::size_of::<ClipboardRasterMatch>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||!effect.performed(1)?{return Ok(Default::default());}
        let Some((candidate,mut progress))=roster.read(self.index,&mut effect.nested(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-bytes,..grant}))? else{return Ok(Default::default());};
        self.index+=1;if candidate==self.root{self.result=ClipboardRasterMatch::Found;}progress.copied_bytes+=bytes;Ok(progress)
    }
}

impl semio_framework_value::RetireOwned for ClipboardRasterLookup {
    type RetirementCursor=<Root as semio_framework_value::RetireOwned>::RetirementCursor;
    fn retirement_seed(self)->Self::RetirementCursor{self.root.retirement_seed()}
    fn retirement_birth_bytes(&self)->Option<usize>{self.root.retirement_birth_bytes()}
    fn controlled_retirement_supported()->bool{true}
}
