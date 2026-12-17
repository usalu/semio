/// 📚️ Retains source chunks in individually funded pages before paged XML scanning.
#[derive(semio_framework_value::RetireOwned)]
pub struct SvgPagedSourceCopy { identity:usize,length:usize,offset:usize,end:usize,current:Option<SvgSourceCopy>,ready:Option<String>,pages:semio_framework_value::PagedList<String,{usize::MAX}> }
impl SvgPagedSourceCopy {
    /// 🌱️ Admits the inline original source owner.
    pub fn begin(source:&str,owner:&mut Option<Self>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};if owner.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG paged source occupied"));}
        let copy=std::mem::size_of::<Option<Self>>() + std::mem::size_of::<Self>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0||effect.remaining_work_units()?<copy as u64{return Ok(Default::default());}if !effect.performed(copy as u64)?{return Ok(Default::default());}
        *owner=Some(Self{identity:source.as_ptr() as usize,length:source.len(),offset:0,end:0,current:None,ready:None,pages:semio_framework_value::PagedList::new()});Ok(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})
    }
    fn original<'a>(&self,source:&'a str)->Result<&'a str,semio_framework_value::ValueError>{if self.identity!=source.as_ptr() as usize||self.length!=source.len(){return Err(semio_framework_value::ValueError::invariant("SVG paged source changed"));}Ok(source)}
    /// 📄️ Begins a UTF-8 aligned page of at most 4096 bytes.
    pub fn begin_page(&mut self,source:&str,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        self.original(source)?;if self.current.is_some()||self.ready.is_some()||self.offset>=self.length{return Err(semio_framework_value::ValueError::invariant("SVG page is not ready to begin"));}let mut end=(self.offset+4096).min(self.length);while !source.is_char_boundary(end){end-=1;}let receipt=SvgSourceCopy::begin(&source[self.offset..end],&mut self.current,4096,effect)?;if self.current.is_some(){self.end=end;}Ok(receipt)
    }
    /// ⏱️ Advances a single page from its original borrowed range.
    pub fn advance_page(&mut self,source:&str,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(bool,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{self.original(source)?;self.current.as_mut().ok_or_else(||semio_framework_value::ValueError::invariant("SVG source page missing"))?.advance(&source[self.offset..self.end],effect)}
    /// 📤️ Moves a completed page into the owner pending slot.
    pub fn finish_page(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{SvgSourceCopy::take(&mut self.current,&mut self.ready,effect)}
    /// 🎟️ Reserves one original page-list slot.
    pub fn reserve(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::PagedListReservationOutcome<semio_framework_value::RetainedCloneProgress>,semio_framework_value::PagedListReservationFailure>{self.pages.reserve_one_funded(effect)}
    /// 📥️ Places the completed page into the original retained list.
    pub fn append(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome{if self.ready.is_none(){return semio_framework_value::RetainedWorkOutcome{result:Err(semio_framework_value::ValueError::invariant("SVG source page missing")),work:0};}let result=self.pages.push_reserved_effect(&mut self.ready,effect);if self.ready.is_none(){self.offset=self.end;}result}
    /// 🏁️ Reports completion without reading the whole source.
    pub fn is_complete(&self)->bool{self.offset==self.length&&self.current.is_none()&&self.ready.is_none()}
    /// 📖️ Borrows the retained original pages in order.
    pub fn pages(&self)->&semio_framework_value::PagedList<String,{usize::MAX}>{&self.pages}
    /// 🪑️ Reports whether a page-list slot is ready.
    pub fn has_slot(&self)->bool{self.pages.has_reserved_slot()}
}

/// 🔎️ Scans bounded UTF-8 ranges against the original completed page owner.
#[derive(Clone,Copy)]
pub struct SvgPagedSourceScan{identity:usize,length:usize,pages:usize,page:usize,offset:usize,position:usize}
impl SvgPagedSourceScan{
    /// 🌱️ Starts an immutable scan of a complete source.
    pub fn new(source:&SvgPagedSourceCopy)->Result<Self,semio_framework_value::ValueError>{if !source.is_complete(){return Err(semio_framework_value::ValueError::invariant("SVG paged source incomplete"));}Ok(Self{identity:source.identity,length:source.length,pages:source.pages.len(),page:0,offset:0,position:0})}
    /// ⏱️ Borrows at most 256 source bytes without splitting a Unicode scalar.
    pub fn advance<'a>(&mut self,source:&'a SvgPagedSourceCopy,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(Option<&'a str>,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};if !source.is_complete()||source.identity!=self.identity||source.length!=self.length||source.pages.len()!=self.pages{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG source scan owner changed"));}if self.page==self.pages{return Ok((None,Default::default()));}
        let copy=std::mem::size_of::<Option<&str>>() + 2*std::mem::size_of::<usize>();let depth=source.pages.next_get_depth_demand(self.page).map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG source page depth unavailable"))?;let lookup=source.pages.get_source_work_demand(self.page).map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG source page work unavailable"))?;let grant=effect.grant();let available=effect.remaining_work_units()?.saturating_sub(lookup).min(256) as usize;if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth<depth||available==0{return Ok((None,Default::default()));}
        let page=source.pages.get(self.page).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG source page missing"))?;let mut end=(self.offset+available).min(page.len());while end>self.offset&&!page.is_char_boundary(end){end-=1;}if end==self.offset{return Ok((None,Default::default()));}let work=lookup+(end-self.offset) as u64;if !effect.performed(work)?{return Ok((None,Default::default()));}
        let result=&page[self.offset..end];self.position+=end-self.offset;if end==page.len(){self.page+=1;self.offset=0;}else{self.offset=end;}Ok((Some(result),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
    }
    /// 🔤️ Reads one Unicode scalar while preserving the original page boundaries.
    pub fn advance_scalar(&mut self,source:&SvgPagedSourceCopy,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(Option<char>,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};if !source.is_complete()||source.identity!=self.identity||source.length!=self.length||source.pages.len()!=self.pages{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG source scan owner changed"));}if self.page==self.pages{return Ok((None,Default::default()));}
        let copy=std::mem::size_of::<Option<char>>() + 2*std::mem::size_of::<usize>();let depth=source.pages.next_get_depth_demand(self.page).map_err(|_|ValueError::invariant("SVG source page depth unavailable"))?;let lookup=source.pages.get_source_work_demand(self.page).map_err(|_|ValueError::invariant("SVG source page work unavailable"))?;let grant=effect.grant();if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth<depth||effect.remaining_work_units()?<lookup+4{return Ok((None,Default::default()));}
        let page=source.pages.get(self.page).ok_or_else(||ValueError::invariant("SVG source page missing"))?;let character=page[self.offset..].chars().next().ok_or_else(||ValueError::invariant("SVG source page empty"))?;let bytes=character.len_utf8();if !effect.performed(lookup+bytes as u64)?{return Ok((None,Default::default()));}self.offset+=bytes;self.position+=bytes;if self.offset==page.len(){self.page+=1;self.offset=0;}Ok((Some(character),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
    }
    /// 🏁️ Reports that every original page has been scanned.
    pub fn is_complete(&self)->bool{self.page==self.pages}
}
