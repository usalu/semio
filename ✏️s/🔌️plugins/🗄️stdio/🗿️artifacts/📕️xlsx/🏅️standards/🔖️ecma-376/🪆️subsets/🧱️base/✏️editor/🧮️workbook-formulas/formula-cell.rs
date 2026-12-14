//! 🧮 Source-bound classification of a held physical worksheet cell.
use super::{OriginalTurnFailure,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,StepContext,ValueError,receive_original_retained_work,size_of};
use super::sheet_cells::SheetCellWork;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor,revision::{MaterializedRevisionView,XmlNode,XmlRevisionView}};

/// 🏷️ Physical formula shape; shared formulas still require index resolution and translation.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FormulaCellKind{Scalar,Ordinary,Array,SharedMaster,SharedFollower,SharedUnindexed,Other}
/// 🚦 A completed result stays held while the original cell remains held.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FormulaCellStep{Waiting,Progress,Ready}
#[derive(Default)]
pub(super) struct FormulaScan{child:usize,phase:u8,compared:usize,attribute:usize,attribute_phase:u8,text:usize,kind:u8,index:bool,index_attribute:Option<usize>,seen_type:bool,content:bool,name:WorksheetQualifiedNameCursor,namespace:WorksheetNamespaceCursor,attribute_name:WorksheetQualifiedNameCursor,attribute_namespace:WorksheetNamespaceCursor,pub(super) result:Option<FormulaCellKind>}
impl FormulaScan{
    pub(super) fn index_in<'a,V:XmlRevisionView>(&self,view:&'a V,path:[usize;3])->Result<Option<&'a str>,&'static str>{
        let mut node=view.root();for index in path{node=view.child(node,index).ok_or("formula cell path changed")?}node=view.child(node,self.child).ok_or("formula child changed")?;let XmlNode::Element{attrs,..}=view.header(node).0 else{return Err("formula element changed")};Ok(self.index_attribute.and_then(|index|attrs.get(index)).map(|attr|attr.value.as_str()))
    }
    pub(super) fn text_in<'a,V:XmlRevisionView>(&self,view:&'a V,path:[usize;3],index:usize)->Result<Option<Option<&'a str>>,&'static str>{
        let mut node=view.root();for index in path{node=view.child(node,index).ok_or("formula cell path changed")?}node=view.child(node,self.child).ok_or("formula child changed")?;Ok(view.child(node,index).map(|child|match view.header(child).0{XmlNode::Text{text}|XmlNode::CData{text}=>Some(text.as_str()),_=>None}))
    }
    fn next(&mut self){let child=self.child+1;*self=Self{child,..Default::default()}}
    pub(super) fn advance<V:XmlRevisionView>(&mut self,view:&V,path:[usize;3],expected:&str)->Result<(),&'static str>{
        let root=view.root();let data=view.child(root,path[0]).ok_or("formula sheet data changed")?;let row=view.child(data,path[1]).ok_or("formula row changed")?;let cell=view.child(row,path[2]).ok_or("formula cell changed")?;
        let cells=[view.header(root).0,view.header(data).0,view.header(row).0,view.header(cell).0];
        let Some(formula)=view.child(cell,self.child) else{self.result=Some(FormulaCellKind::Scalar);return Ok(())};let node=view.header(formula).0;
        let XmlNode::Element{name,attrs,..}=node else{self.next();return Ok(())};let ancestors=[cells[0],cells[1],cells[2],cells[3],node];
        match self.phase{
            0=>{if self.name.advance(name,1).1{self.phase=1}},
            1=>{let(prefix,local)=self.name.parts(name).ok_or("formula name changed")?;if self.namespace.advance(&ancestors,prefix,1).1{let uri=self.namespace.namespace(&ancestors).or_else(||prefix.is_empty().then_some("")).ok_or("formula namespace unbound")?;if local!="f"||uri.len()!=expected.len(){self.next()}else{self.phase=2}}},
            2=>{let uri=self.namespace.namespace(&ancestors).unwrap_or("");if self.compared<uri.len(){if uri.as_bytes()[self.compared]!=expected.as_bytes()[self.compared]{self.next();return Ok(())}self.compared+=1}if self.compared==uri.len(){self.phase=3}},
            3=>{if self.seen_type&&(self.kind!=2||self.index)||self.attribute==attrs.len(){if self.kind==2{self.phase=4}else{self.result=Some(match self.kind{0=>FormulaCellKind::Ordinary,1=>FormulaCellKind::Array,_=>FormulaCellKind::Other})}}else{let attr=&attrs[self.attribute];if self.attribute_phase==0{if self.attribute_name.advance(&attr.name,1).1{self.attribute_phase=1}}else{let(prefix,local)=self.attribute_name.parts(&attr.name).ok_or("formula attribute name changed")?;let unqualified=prefix.is_empty()&&self.attribute_name.is_unprefixed();if !unqualified&&prefix!="xml"&&prefix!="xmlns"{if !self.attribute_namespace.advance(&ancestors,prefix,1).1{return Ok(())}self.attribute_namespace.namespace(&ancestors).ok_or("formula attribute namespace unbound")?;}if unqualified&&local=="t"&&!self.seen_type{self.seen_type=true;self.kind=match attr.value.as_str(){"normal"=>0,"array"=>1,"shared"=>2,_=>3}}else if unqualified&&local=="si"&&!self.index{self.index=true;self.index_attribute=Some(self.attribute)}self.attribute+=1;self.attribute_phase=0;self.attribute_name=Default::default();self.attribute_namespace=Default::default()}}},
            4=>{if let Some(text)=view.child(formula,self.text){match view.header(text).0{XmlNode::Text{text}|XmlNode::CData{text}=>self.content|=!text.is_empty(),_=>{}}self.text+=1}else{self.result=Some(if !self.index{FormulaCellKind::SharedUnindexed}else if self.content{FormulaCellKind::SharedMaster}else{FormulaCellKind::SharedFollower})}},
            _=>return Err("invalid formula classification state"),
        }Ok(())
    }
}
/// 🧷 Borrows a held cell for every scan and prevents its acknowledgement until close.
pub struct FormulaCellWork<'a,'b,'c,'d>{pub(super) cell:&'a SheetCellWork<'b,'c,'d>,pub(super) scan:FormulaScan,settled:bool}
impl<'a,'b,'c,'d> FormulaCellWork<'a,'b,'c,'d>{
    /// 📏 Quotes fixed classification custody.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds classification to one held, source-authenticated cell.
    pub fn receive(cell:&'a SheetCellWork<'b,'c,'d>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if cell.cell(cx)?.is_none()||output.is_some(){return Err(ValueError::invariant("formula cell absent").into())}let d=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(d){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=Some(Self{cell,scan:Default::default(),settled:false});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,cx:&StepContext<'_>)->Result<(),ValueError>{if !self.settled||self.cell.cell(cx)?.is_none(){return Err(ValueError::invariant("formula cell source changed"))}Ok(())}
    /// 📏 Quotes one fixed cursor transition.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<FormulaScan>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// ⏭️ Scans one element, namespace unit, attribute or formula-text child.
    pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<FormulaCellStep,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if self.scan.result.is_some(){return Ok(FormulaCellStep::Ready)}let cell=self.cell.cell(cx)?.ok_or_else(||ValueError::invariant("formula cell absent"))?;let expected=self.cell.cursor.namespace(cell.original_root).ok_or_else(||ValueError::invariant("formula worksheet namespace absent"))?;let insertion=self.cell.target.insertion_view(cx)?;let d=Self::demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(d){return Ok(FormulaCellStep::Waiting)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};match insertion.as_ref(){Some(view)=>self.scan.advance(view,cell.position.path,expected),None=>self.scan.advance(&MaterializedRevisionView::new(cell.original_root),cell.position.path,expected)}.map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?;Ok(RetainedCloneStep::Complete(progress))})? else{return Ok(FormulaCellStep::Waiting)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(if self.scan.result.is_some(){FormulaCellStep::Ready}else{FormulaCellStep::Progress})
    }
    /// 🔎 Reports only formula shape; cached values never replace a formula.
    pub fn kind(&self,cx:&StepContext<'_>)->Result<Option<FormulaCellKind>,ValueError>{self.current(cx)?;Ok(self.scan.result)}
    /// ♻️ Returns the allocation-free classifier on its original retirement issuer.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.cell.target.retirement_read(cx)?;let d=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if cx.retirement_should_yield()||!cx.admit_work_step(d)?{return Ok(false)}let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())}
}
