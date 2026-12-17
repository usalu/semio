/// 📥️ Copies a borrowed command payload into an owned cursor source under the original wallet.
#[derive(semio_framework_value::RetireOwned)]
pub struct SvgSourceCopy { identity: usize, length: usize, position: usize, text: String }
impl SvgSourceCopy {
    /// 🌱️ Admits a bounded original source buffer without copying the payload.
    pub fn begin(source: &str, owner: &mut Option<Self>, release_ceiling: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
        if owner.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG source copy slot occupied")); }
        if source.len() > release_ceiling { return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"SVG source needs paged input")); }
        let copy=std::mem::size_of::<Option<Self>>() + std::mem::size_of::<Self>(); let grant=effect.grant();
        if grant.maximum_items==0 || grant.maximum_copy_bytes<copy || grant.maximum_capacity_bytes<source.len() || grant.maximum_depth==0 || effect.remaining_work_units()?<copy as u64 { return Ok(Default::default()); }
        if effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG source allocation marker occupied")); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *owner=Some(Self{identity:source.as_ptr() as usize,length:source.len(),position:0,text:String::new()});*effect.actual()=Some(0);
        let text=&mut owner.as_mut().expect("SVG source owner retained").text;
        if text.try_reserve_exact(source.len()).is_err() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"SVG source allocation failed").with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})); }
        let actual=text.capacity();*effect.actual()=Some(actual);let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:actual,..Default::default()};
        if actual>grant.maximum_capacity_bytes || actual>release_ceiling { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG source allocation exceeds admitted bound").with_retained_progress(receipt)); }
        Ok(receipt)
    }
    /// ⏱️ Copies at most 256 original UTF-8 bytes under the caller grant.
    pub fn advance(&mut self,source:&str,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(bool,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
        if self.identity!=source.as_ptr() as usize || self.length!=source.len(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG source identity changed"));}
        if self.position==self.length{return Ok((true,Default::default()));}
        let grant=effect.grant();let available=(self.length-self.position).min(256).min(grant.maximum_copy_bytes).min(effect.remaining_work_units()? as usize);let mut end=self.position+available;while end>self.position&&!source.is_char_boundary(end){end-=1;}let bytes=end-self.position;
        if bytes==0 || grant.maximum_items==0 || grant.maximum_copy_bytes<bytes || grant.maximum_depth==0 || effect.remaining_work_units()?<bytes as u64{return Ok((false,Default::default()));}
        if !effect.performed(bytes as u64)?{return Ok((false,Default::default()));}
        self.text.push_str(&source[self.position..end]);self.position=end;Ok((self.position==self.length,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
    }
    /// 📦️ Transfers a complete source without cloning its backing.
    pub fn take(owner:&mut Option<Self>, output:&mut Option<String>, effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
        if output.is_some()||!owner.as_ref().is_some_and(|o|o.position==o.length){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG source copy not ready"));}
        let copy=std::mem::size_of::<Option<Self>>() + std::mem::size_of::<Option<String>>();let grant=effect.grant();
        if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0||effect.remaining_work_units()?<copy as u64{return Ok(Default::default());}if !effect.performed(copy as u64)?{return Ok(Default::default());}
        *output=Some(owner.take().expect("SVG source retained").text);Ok(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})
    }
}
