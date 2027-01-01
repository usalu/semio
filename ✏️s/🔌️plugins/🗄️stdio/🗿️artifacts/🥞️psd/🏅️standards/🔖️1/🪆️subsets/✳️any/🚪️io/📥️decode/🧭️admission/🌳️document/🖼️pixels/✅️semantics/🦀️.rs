//! ✅️ Bounded semantic preflight for a faithful editable PSD layer subset.
use semio_s_artifact_stdio_psd::{PsdBlend,PsdColorMode,PsdError,PsdHeader,PsdRect,PsdSourceSpan};
use semio_s_artifact_stdio_psd_document_plan::PsdDocumentPlan;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;
use std::sync::atomic::{AtomicUsize,Ordering};
static NEXT_VALIDATION_ID:AtomicUsize=AtomicUsize::new(1);

/// 🌓️ The supported pixel and group-marker kinds in PSD source order.
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub enum PsdLayerKind { Pixel,GroupStart,GroupEnd }
fn editable_pixel_blend(blend: PsdBlend) -> bool {
    use PsdBlend::*;
    matches!(blend, Normal | Multiply | Screen | Overlay | Darken | Lighten | ColorDodge | ColorBurn |
        HardLight | SoftLight | Difference | Exclusion | Hue | Saturation | Color | Luminosity)
}

/// 🗣️ The encoding of an original source-backed layer name.
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub enum PsdNameEncoding { Ascii,Utf16Be }
/// 🏷️ An immutable name span in the original encoded source.
#[derive(Clone,Copy,semio_framework_value::RetireOwned)]
pub struct PsdSemanticName { pub span:PsdSourceSpan,pub encoding:PsdNameEncoding }
/// 🎭️ Supported pixel-mask geometry and flags.
#[derive(Clone,Copy,semio_framework_value::RetireOwned)]
pub struct PsdSemanticMask { pub rect:PsdRect,pub default_color:u8,pub disabled:bool }
/// 🧱️ One validated layer event bound to its original source allocation.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdSemanticLayer { index:usize,kind:PsdLayerKind,rect:PsdRect,name:PsdSemanticName,mask:Option<PsdSemanticMask>,visible:bool,opacity:u8,blend:PsdBlend,validation_id:usize }
impl PsdSemanticLayer {
    /// 🔢️ Returns the record index in PSD source order.
    pub fn index(&self)->usize { self.index }
    /// 🧭️ Returns the validated kind.
    pub fn kind(&self)->PsdLayerKind { self.kind }
    /// 📐️ Returns the validated signed layer rectangle.
    pub fn rect(&self)->PsdRect { self.rect }
    /// 📛️ Returns the original name span and encoding.
    pub fn name(&self)->PsdSemanticName { self.name }
    /// 🪟️ Returns the supported pixel mask, if any.
    pub fn mask(&self)->Option<PsdSemanticMask> { self.mask }
    /// 👁️ Returns the layer visibility.
    pub fn visible(&self)->bool { self.visible }
    /// 🌫️ Returns the exact source opacity byte.
    pub fn opacity(&self)->u8 { self.opacity }
    /// 🎨️ Returns the validated pixel blend.
    pub fn blend(&self)->PsdBlend { self.blend }
    pub(super) fn belongs_to(&self,id:usize)->bool { self.validation_id==id }
}
/// 🔐️ A primary plan whose complete supported semantic stream passed validation.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdValidatedPlan { plan:PsdDocumentPlan,validation_id:usize }
impl PsdValidatedPlan {
    /// 📎️ Borrows the validated original source.
    pub fn source_bytes(&self)->&[u8] { self.plan.source_bytes() }
    /// 🪪️ Returns the validated original image header.
    pub fn header(&self)->PsdHeader { self.plan.header() }
    pub(super) fn into_parts(self)->(PsdDocumentPlan,usize) { (self.plan,self.validation_id) }
}
/// 📊️ Reports the private semantic cursor and pending event.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PsdSemanticProgress { pub layer:usize,pub phase:u8,pub depth:usize,pub name_units:usize,pub work:u64,pub ready:bool,pub done:bool }
/// 🪢️ One original plan and one bounded, private semantic event.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdSemanticCursor {
    plan:Option<PsdDocumentPlan>,validation_id:usize,layer:usize,phase:u8,at:usize,end:usize,name:PsdSemanticName,ascii_at:usize,unicode_at:usize,unicode_end:usize,unicode_seen:bool,nul_seen:bool,high_surrogate:bool,
    section:u32,divider_seen:bool,mask:Option<PsdSemanticMask>,entry:usize,seen:[bool;5],depth:usize,maximum_depth:usize,maximum_name_units:usize,pending:Option<PsdSemanticLayer>,
    faulted:bool,cancelled:bool,failure:Option<ValueError>,completed_work:u64,last_items:usize,last_copy:usize,
}
fn supported_section(section:u32)->bool { matches!(section,1..=3) }
fn empty_group_channel(bytes:&[u8])->bool { bytes==[0,0] }
fn unicode_padding(bytes:&[u8])->bool { matches!(bytes.len(),0|2)&&bytes.iter().all(|byte|*byte==0) }
fn u32_at(source:&[u8],at:usize,end:usize)->Result<u32,PsdError> { let next=at.checked_add(4).filter(|next|*next<=end).ok_or(PsdError::Truncated("layer metadata"))?;Ok(u32::from_be_bytes(source[at..next].try_into().unwrap())) }
fn i32_at(source:&[u8],at:usize,end:usize)->Result<i32,PsdError> { Ok(u32_at(source,at,end)? as i32) }
fn rect_at(source:&[u8],at:usize,end:usize)->Result<PsdRect,PsdError> { Ok(PsdRect { top:i32_at(source,at,end)?,left:i32_at(source,at+4,end)?,bottom:i32_at(source,at+8,end)?,right:i32_at(source,at+12,end)? }) }
fn validate_rect(rect:PsdRect,maximum:u32,nonempty:bool)->Result<(),PsdError> {
    if rect.right<rect.left || rect.bottom<rect.top { return Err(PsdError::Malformed("layer rectangle")) }let (width,height)=(rect.width(),rect.height());
    if width>maximum as usize||height>maximum as usize { return Err(PsdError::Limit { what:"layer side in pixels",requested:width.max(height) as u64,limit:maximum as u64 }) }
    if nonempty&&(width==0||height==0) { return Err(PsdError::Malformed("empty pixel layer")) }Ok(())
}
impl PsdSemanticCursor {
    /// 🎟️ Takes one completed primary plan without allocating metadata.
    pub fn new(plan:PsdDocumentPlan,maximum_depth:usize,maximum_name_units:usize)->Result<Self,(PsdError,PsdDocumentPlan)> { let header=plan.header();if header.source_color_mode!=PsdColorMode::Rgb { return Err((PsdError::UnsupportedColorMode(header.source_color_mode.code()),plan)) }if header.depth!=8 { return Err((PsdError::UnsupportedDepth(header.depth),plan)) }if let Err(error)=plan.validate_editable_scope() { return Err((error,plan)) }let id=match NEXT_VALIDATION_ID.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|value|value.checked_add(1)) { Ok(value)=>value,Err(_)=>return Err((PsdError::Malformed("semantic identity exhausted"),plan)) };Ok(Self { plan:Some(plan),validation_id:id,layer:0,phase:0,at:0,end:0,name:PsdSemanticName { span:PsdSourceSpan { start:0,end:0 },encoding:PsdNameEncoding::Ascii },ascii_at:0,unicode_at:0,unicode_end:0,unicode_seen:false,nul_seen:false,high_surrogate:false,section:0,divider_seen:false,mask:None,entry:0,seen:[false;5],depth:0,maximum_depth,maximum_name_units,pending:None,faulted:false,cancelled:false,failure:None,completed_work:0,last_items:0,last_copy:0 }) }
    /// 📎️ Borrows the single original source allocation.
    pub fn source_bytes(&self)->&[u8] { self.plan.as_ref().map_or(&[],PsdDocumentPlan::source_bytes) }
    /// 🚦️ Reports a private event or completed validated stream.
    pub fn progress(&self)->PsdSemanticProgress { PsdSemanticProgress { layer:self.layer,phase:self.phase,depth:self.depth,name_units:if self.phase==2 { (self.unicode_at-self.name.span.start)/2 }else if self.phase==3 { self.ascii_at-self.name.span.start }else { 0 },work:self.completed_work,ready:self.phase==5&&!self.faulted&&!self.cancelled,done:self.phase==6&&!self.faulted&&!self.cancelled } }
    /// 🧮️ Quotes one bounded metadata, name-unit or channel action.
    pub fn next_work_units(&self)->u64 { if self.faulted||self.cancelled||self.phase>=5 { 0 }else{1} }
    /// ⛽️ Quotes the next inline metadata action and its depth.
    pub fn next_demand(&self)->RetirementDemand { if self.faulted||self.cancelled||self.phase>=5 { return Default::default() }let copy=match self.phase { 0=>size_of::<PsdDocumentPlan>()+size_of::<PsdSemanticLayer>()+64,1=>size_of::<PsdSemanticName>()+32,2|3=>8,4=>size_of::<PsdSemanticLayer>()+32,_=>0 };RetirementDemand { copy_bytes:copy,depth:2,..Default::default() } }
    /// 🧾️ Reports the last paid metadata action.
    pub fn last_turn_progress(&self)->RetainedCloneProgress { RetainedCloneProgress { copied_items:self.last_items,copied_bytes:self.last_copy,..Default::default() } }
    fn remaining(&mut self,effect:&RetainedAllocationEffect<'_>)->Result<u64,PsdError> { match effect.remaining_work_units() { Ok(value)=>Ok(value),Err(error)=>{self.failure=Some(error);self.faulted=true;Err(PsdError::Malformed("semantic work receipt"))} } }
    fn performed(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,PsdError> { match effect.performed(1) { Ok(true)=>{let Some(total)=self.completed_work.checked_add(1) else {self.faulted=true;return Err(PsdError::Malformed("semantic work total"))};self.completed_work=total;Ok(true)},Ok(false)=>Ok(false),Err(error)=>{self.failure=Some(error);self.faulted=true;Err(PsdError::Malformed("semantic work receipt"))} } }
    /// ▶️ Advances one paid metadata, name-unit or channel action.
    pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(PsdSemanticProgress,RetainedCloneProgress),PsdError> { self.advance_while(effect,&mut || true) }
    /// ⏱️ Stops before the next bounded action when the checkpoint closes.
    pub fn advance_while(&mut self,effect:&mut RetainedAllocationEffect<'_>,keep_going:&mut dyn FnMut()->bool)->Result<(PsdSemanticProgress,RetainedCloneProgress),PsdError> {
        self.last_items=0;self.last_copy=0;if self.cancelled { return Err(PsdError::Cancelled) }if self.faulted { return Err(PsdError::Malformed("semantic cursor")) }if self.phase>=5||!keep_going() { return Ok((self.progress(),self.last_turn_progress())) }
        let demand=self.next_demand();let grant=effect.grant();if grant.maximum_items==0||!retained_clone_grant_admits(grant,demand)||self.remaining(effect)?==0 { return Ok((self.progress(),self.last_turn_progress())) }if !self.performed(effect)? { return Ok((self.progress(),self.last_turn_progress())) }self.last_items=1;self.last_copy=demand.copy_bytes;
        let result:Result<(),PsdError>=(|| { match self.phase {
            0 => { let plan=self.plan.as_ref().unwrap();if self.layer==plan.layer_count() { if self.depth!=0 { return Err(PsdError::Malformed("unclosed layer group")) }self.phase=6; }else {
                let layer=plan.layer(self.layer).ok_or(PsdError::Malformed("layer plan"))?;let record=layer.record;if record.clipping!=0||record.flags & !2 != 0 { return Err(PsdError::Malformed("unsupported layer appearance")) }
                let source=plan.source_bytes();let extra=record.extra;let mask_len=u32_at(source,extra.start,extra.end)? as usize;let mask_start=extra.start+4;let mask_end=mask_start.checked_add(mask_len).filter(|n|*n<=extra.end).ok_or(PsdError::Truncated("layer mask"))?;
                self.mask=if mask_len==0 { None }else { if mask_len!=20 { return Err(PsdError::Malformed("unsupported layer mask")) }let rect=rect_at(source,mask_start,mask_end)?;validate_rect(rect,plan.header().version.maximum_dimension(),true)?;let default_color=source[mask_start+16];let flags=source[mask_start+17];if !matches!(default_color,0|255)||flags & !2 != 0||source[mask_start+18]!=0||source[mask_start+19]!=0 { return Err(PsdError::Malformed("unsupported layer mask")) }Some(PsdSemanticMask { rect,default_color,disabled:flags & 2 != 0 }) };
                let blend_len=u32_at(source,mask_end,extra.end)? as usize;if blend_len!=0 { return Err(PsdError::Malformed("unsupported blending ranges")) }let name_at=mask_end+4;let length=usize::from(*source.get(name_at).filter(|_|name_at<extra.end).ok_or(PsdError::Truncated("layer name"))?);if length>self.maximum_name_units { return Err(PsdError::Limit { what:"layer name units",requested:length as u64,limit:self.maximum_name_units as u64 }) }let name_start=name_at+1;let name_end=name_start.checked_add(length).filter(|n|*n<=extra.end).ok_or(PsdError::Truncated("layer name"))?;let padded=(4-(length+1)%4)%4;self.at=name_end.checked_add(padded).filter(|n|*n<=extra.end).ok_or(PsdError::Truncated("layer name"))?;self.end=extra.end;self.name=PsdSemanticName { span:PsdSourceSpan { start:name_start,end:name_end },encoding:PsdNameEncoding::Ascii };self.unicode_seen=false;self.nul_seen=false;self.high_surrogate=false;self.divider_seen=false;self.section=0;self.seen=[false;5];self.entry=layer.channels_start;self.phase=1; } },
            1 => { if self.at==self.end { if self.unicode_seen { self.phase=4; }else { self.ascii_at=self.name.span.start;self.phase=3; } }else {
                let plan=self.plan.as_ref().unwrap();let source=plan.source_bytes();let header=self.at.checked_add(12).filter(|n|*n<=self.end).ok_or(PsdError::Truncated("layer tagged block"))?;if &source[self.at..self.at+4]!=b"8BIM" { return Err(PsdError::Malformed("unsupported tagged block signature")) }let key=&source[self.at+4..self.at+8];let length=u32_at(source,self.at+8,self.end)? as usize;let data_end=header.checked_add(length).filter(|n|*n<=self.end).ok_or(PsdError::Truncated("layer tagged block"))?;let next=data_end.checked_add(length%2).filter(|n|*n<=self.end).ok_or(PsdError::Truncated("layer tagged block"))?;self.at=next;
                match key { b"luni" => { if self.unicode_seen { return Err(PsdError::Malformed("duplicate Unicode name")) }let count=u32_at(source,header,data_end)? as usize;if count>self.maximum_name_units { return Err(PsdError::Limit { what:"layer name units",requested:count as u64,limit:self.maximum_name_units as u64 }) }let start=header+4;let end=count.checked_mul(2).and_then(|n|start.checked_add(n)).filter(|n|*n<=data_end).ok_or(PsdError::Malformed("Unicode name extent"))?;if !unicode_padding(&source[end..data_end]) { return Err(PsdError::Malformed("Unicode name padding")) }self.name=PsdSemanticName { span:PsdSourceSpan { start,end },encoding:PsdNameEncoding::Utf16Be };self.unicode_at=start;self.unicode_end=end;self.unicode_seen=true;self.nul_seen=false;self.high_surrogate=false;self.phase=2; },
                    b"lsct"|b"lsdk" => { if self.divider_seen||!matches!(length,4|12) { return Err(PsdError::Malformed("unsupported layer divider")) }let section=u32_at(source,header,data_end)?;if !supported_section(section) { return Err(PsdError::Malformed("unsupported layer divider")) }if length%2!=0&&source[data_end]!=0 { return Err(PsdError::Malformed("layer tagged block padding")) }if length==12&&(&source[header+4..header+8]!=b"8BIM"||&source[header+8..header+12]!=b"norm") { return Err(PsdError::Malformed("unsupported group blend")) }self.section=section;self.divider_seen=true; },
                    _=>return Err(PsdError::Malformed("unsupported layer tagged block")),
                } } },
            2 => { if self.unicode_at==self.unicode_end { if self.high_surrogate { return Err(PsdError::Malformed("Unicode layer name")) }self.phase=1; }else { let source=self.plan.as_ref().unwrap().source_bytes();let unit=u16::from_be_bytes([source[self.unicode_at],source[self.unicode_at+1]]);
                if unit==0 { if self.high_surrogate { return Err(PsdError::Malformed("Unicode layer name")) }if !self.nul_seen { self.name.span.end=self.unicode_at;self.nul_seen=true; } }else { if self.nul_seen { return Err(PsdError::Malformed("Unicode layer name")) }if (0xd800..=0xdbff).contains(&unit) { if self.high_surrogate { return Err(PsdError::Malformed("Unicode layer name")) }self.high_surrogate=true; }else if (0xdc00..=0xdfff).contains(&unit) { if !self.high_surrogate { return Err(PsdError::Malformed("Unicode layer name")) }self.high_surrogate=false; }else if self.high_surrogate { return Err(PsdError::Malformed("Unicode layer name")) } }self.unicode_at+=2; } },
            3 => { if self.ascii_at==self.name.span.end { self.phase=4; }else { let byte=self.plan.as_ref().unwrap().source_bytes()[self.ascii_at];if !byte.is_ascii()||byte==0 { return Err(PsdError::Malformed("unsupported legacy layer name")) }self.ascii_at+=1; } },
            4 => { let plan=self.plan.as_ref().unwrap();let layer=plan.layer(self.layer).ok_or(PsdError::Malformed("layer plan"))?;if self.entry<layer.channels_end { let channel=plan.channel(self.entry).ok_or(PsdError::Malformed("channel plan"))?;let slot=match channel.id { 0..=2=>channel.id as usize,-1=>3,-2=>4,_=>return Err(PsdError::Malformed("unsupported layer channel")) };if self.seen[slot] { return Err(PsdError::Malformed("duplicate layer channel")) }if self.section!=0 && (slot==4 || !plan.source_bytes().get(channel.span.start..channel.span.end).is_some_and(empty_group_channel)) { return Err(PsdError::Malformed("unsupported group channel")) }self.seen[slot]=true;self.entry+=1; }else {
                let kind=match self.section { 0=>PsdLayerKind::Pixel,1|2=>PsdLayerKind::GroupStart,3=>PsdLayerKind::GroupEnd,_=>return Err(PsdError::Malformed("layer divider")) };
                let blend = PsdBlend::from_key(layer.record.blend_key);
                if blend != PsdBlend::Normal && (kind != PsdLayerKind::Pixel || !editable_pixel_blend(blend)) { return Err(PsdError::Malformed("unsupported layer appearance")); }
                if kind==PsdLayerKind::Pixel { validate_rect(layer.record.rect,plan.header().version.maximum_dimension(),true)?;if self.seen[..3].iter().any(|seen|!*seen)||self.seen[4]!=self.mask.is_some() { return Err(PsdError::Malformed("unsupported pixel channels or mask")) } }
                else { validate_rect(layer.record.rect,plan.header().version.maximum_dimension(),false)?;if self.mask.is_some()||layer.record.rect.width()!=0||layer.record.rect.height()!=0||kind==PsdLayerKind::GroupEnd&&layer.record.opacity!=255 { return Err(PsdError::Malformed("unsupported group payload")) }if kind==PsdLayerKind::GroupEnd { self.depth=self.depth.checked_add(1).ok_or(PsdError::Malformed("group depth"))?;if self.depth>self.maximum_depth { return Err(PsdError::Limit { what:"group depth",requested:self.depth as u64,limit:self.maximum_depth as u64 }) } }else { self.depth=self.depth.checked_sub(1).ok_or(PsdError::Malformed("unbalanced layer group"))?; } }
                self.pending=Some(PsdSemanticLayer { index:self.layer,kind,rect:layer.record.rect,name:self.name,mask:self.mask,visible:layer.record.flags & 2 == 0,opacity:layer.record.opacity,blend,validation_id:self.validation_id });self.phase=5; } },
            _=>return Err(PsdError::Malformed("semantic cursor phase")),
        }Ok(()) })();if let Err(error)=result { self.faulted=true;return Err(error) }Ok((self.progress(),self.last_turn_progress()))
    }
    /// 📤️ Moves one validated event under the original movement grant.
    pub fn take_layer(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(PsdSemanticLayer,RetainedCloneProgress)>,PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled) }if !self.progress().ready { return Err(PsdError::Malformed("incomplete semantic layer")) }let copy=size_of::<PsdSemanticLayer>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth<1||self.remaining(effect)?==0 { return Ok(None) }if !self.performed(effect)? { return Ok(None) }let event=self.pending.take().unwrap();self.layer+=1;self.phase=0;Ok(Some((event,RetainedCloneProgress { copied_items:1,copied_bytes:copy,..Default::default() })))
    }
    /// 📦️ Moves the original plan only after the whole semantic stream validates.
    pub fn take_validated(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(PsdValidatedPlan,RetainedCloneProgress)>,PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled) }if !self.progress().done { return Err(PsdError::Malformed("incomplete semantic document")) }let copy=size_of::<PsdValidatedPlan>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth<1||self.remaining(effect)?==0 { return Ok(None) }if !self.performed(effect)? { return Ok(None) }let plan=PsdValidatedPlan { plan:self.plan.take().unwrap(),validation_id:self.validation_id };self.phase=7;Ok(Some((plan,RetainedCloneProgress { copied_items:1,copied_bytes:copy,..Default::default() })))
    }
    /// 🛑️ Cancels while retaining the original plan and pending event.
    pub fn cancel(&mut self) { self.cancelled=true; }
}
#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
