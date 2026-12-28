//! 🧺️ Fonts that arrive at run time: admitted in small steps, shared by content root and released with their last owner.
use super::FONT_SOURCES;
use semio_framework_2d_text_font::library::admit_font;
use semio_framework_2d_text_font::work::slot;
use semio_framework_2d_text_font::{AdmittedFont, FontFaceAdmissionJob, FontOutlineLimits, FontProgress, StaticFontBytes};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::RetainedAllocationEffect as Effect;
use semio_framework_value_persistent::list::PagedList;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// 🔢️ Carried faces a host keeps admitted at once.
pub const MAX_CARRIED_FACES: usize = 256;
/// 📦️ Bytes the carried faces of a host may weigh together.
pub const MAX_CARRIED_BYTES: usize = 256 << 20;

/// 🗃️ The bytes of a face: compiled in, or carried by a document.
#[derive(Clone)]
pub enum FontBytes {
    Built(StaticFontBytes),
    Carried(Arc<[u8]>),
}

impl AsRef<[u8]> for FontBytes {
    fn as_ref(&self) -> &[u8] {
        match self { Self::Built(bytes) => bytes.0, Self::Carried(bytes) => bytes }
    }
}
semio_framework_value::artifact_retire_leaf!(FontBytes);

/// 🔤️ One admitted carried face with the emoji fallback behind it, as every consumer shares it.
pub type FaceSet = Arc<Vec<AdmittedFont<FontBytes>>>;

/// 🤝️ The admitted faces of carried fonts by content root: one admission serves layout, canvas, outlines and exports. The
/// caller hands in bytes its blob store verified against the root.
pub struct CarriedFonts {
    entries: BTreeMap<[u8; 32], (FaceSet, usize, BTreeSet<String>)>,
    held: usize,
    maximum_faces: usize,
    maximum_bytes: usize,
}

impl CarriedFonts {
    /// 🆕️ A store bounded in faces and bytes.
    pub fn new(maximum_faces: usize, maximum_bytes: usize) -> Self {
        Self { entries: BTreeMap::new(), held: 0, maximum_faces, maximum_bytes }
    }

    /// 🔎️ The admitted faces of `root`, now also held by `owner`; `None` when they have to be admitted.
    pub fn claim(&mut self, root: &[u8; 32], owner: &str) -> Option<FaceSet> {
        self.entries.get_mut(root).map(|(faces, _, owners)| { owners.insert(owner.to_string()); faces.clone() })
    }

    /// ➕️ Keeps the result of an admission; a full store refuses instead of dropping a font in use.
    pub fn insert(&mut self, root: [u8; 32], faces: FaceSet, bytes: usize, owner: &str) -> Result<FaceSet, &'static str> {
        if let Some(known) = self.claim(&root, owner) { return Ok(known); }
        if self.entries.len() >= self.maximum_faces || self.held.saturating_add(bytes) > self.maximum_bytes { return Err("font.store-full"); }
        self.entries.insert(root, (faces.clone(), bytes, BTreeSet::from([owner.to_string()])));
        self.held += bytes;
        Ok(faces)
    }

    /// 🚪️ Forgets `owner`; answers the faces no owner needs any more, for the caller to retire.
    pub fn release(&mut self, owner: &str) -> Vec<FaceSet> {
        let gone = self.entries.iter_mut().filter_map(|(root, (_, _, owners))| (owners.remove(owner) && owners.is_empty()).then_some(*root)).collect::<Vec<_>>();
        gone.into_iter().filter_map(|root| self.entries.remove(&root)).map(|(faces, bytes, _)| { self.held -= bytes; faces }).collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn bytes(&self) -> usize {
        self.held
    }
}

#[derive(semio_framework_value::RetireOwned)]
pub struct CarriedOwners{source:Option<std::sync::Arc<[u8]>>,child:Option<FontFaceAdmissionJob<FontBytes>>,children:PagedList<FontFaceAdmissionJob<FontBytes>,{usize::MAX}>,output:Option<Vec<AdmittedFont<FontBytes>>>,failure:Option<&'static str>}
/// ⏳️ Admits a carried face and then the emoji fallback, one record per step.
pub struct CarriedFontAdmissionJob{owners:CarriedOwners,limits:FontOutlineLimits,indices:[usize;32],count:usize,at:usize,work:u64,cancelled:bool,reserved:bool}
impl RetireOwned for CarriedFontAdmissionJob{type RetirementCursor=<CarriedOwners as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{self.owners.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.owners.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{true}}
impl CarriedFontAdmissionJob{
 /// 🛂️ Checks the file's bounds and licence before any face work.
 pub fn new(bytes:Arc<[u8]>,limits:FontOutlineLimits)->Self{let mut indices=[0;32];let mut count=1;for(index,source)in FONT_SOURCES.iter().enumerate(){if source.family=="Noto Emoji"&&count<32{indices[count-1]=index;count+=1;}}let failure=admit_font(&bytes,&[],0).err();Self{owners:CarriedOwners{source:Some(bytes),child:None,children:PagedList::new(),output:Some(Vec::new()),failure},limits,indices,count,at:0,work:0,cancelled:false,reserved:false}}
 fn step(&mut self,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut Effect<'_>)->Result<(),&'static str>{if !work.can_step(){return Ok(());}if !self.reserved{if !work.contiguous(self.owners.output.as_mut().ok_or("output absent")?,self.count,effect.actual())?{return Ok(());}self.reserved=true;return Ok(());}if self.owners.child.is_none(){let source=if self.at==0{FontBytes::Carried(self.owners.source.clone().ok_or("source absent")?)}else{FontBytes::Built(FONT_SOURCES[self.indices[self.at-1]].bytes)};self.owners.child=Some(FontFaceAdmissionJob::new(source,self.limits));return Ok(());}if !self.owners.child.as_mut().ok_or("child absent")?.advance(1,work)?.done{return Ok(());}if !slot(work,&mut self.owners.children,effect)?||!work.vec_slot(self.owners.output.as_mut().ok_or("output absent")?)?{return Ok(());}let output=self.owners.child.as_mut().ok_or("child absent")?.take_result()?;work.vec_push(self.owners.output.as_mut().ok_or("output absent")?,output).map_err(|_|"Font catalog result copy authority")?;{let value=self.owners.child.take().ok_or("child absent")?;work.push(&mut self.owners.children,value)}.map_err(|_|"Font catalog child reservation lost")?;self.at+=1;Ok(())}
 pub fn advance(&mut self,grant:usize,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger,effect:&mut Effect<'_>)->Result<FontProgress,&'static str>{let entered=work.enter();let result=(||{if grant==0{return Err("Invalid font catalog grant".into());}if self.cancelled{return Err("Font catalog cancelled".into());}if let Some(error)=&self.owners.failure{return Err(error.clone());}for _ in 0..(if entered.is_some(){grant.min(work.remaining().maximum_items)}else{0}){if self.at==self.count{break;}if self.work==self.limits.max_work{return Err(self.owners.failure.insert("Font catalog work limit exceeded".into()).clone());}if let Err(error)=self.step(work,effect){self.owners.failure=Some(error.clone());return Err(error);}if work.blocked(){break;}self.work+=1;work.note_source(entered==Some(true));}Ok(FontProgress{phase:if self.at==self.count{"complete"}else{"admitting"},work:self.work,done:self.at==self.count})})();if entered.is_some(){work.exit();}result}
 pub fn result(&self)->Result<&[AdmittedFont<FontBytes>],&'static str>{if self.cancelled||self.owners.failure.is_some()||self.at!=self.count{return Err("Font catalog incomplete".into());}self.owners.output.as_deref().ok_or_else(||"Font catalog ownership transferred".into())}
 pub fn take_result(&mut self)->Result<Vec<AdmittedFont<FontBytes>>,&'static str>{self.result()?;Ok(self.owners.output.take().unwrap())}
 pub fn cancel(&mut self){self.cancelled=true;}
}
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
