//! 🧮 Bounded discovery of workbook calculation-property children.
use semio_s_artifact_stdio_xlsx_base_vocabulary::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor,SML_NS,SML_NS_STRICT};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 📍 Records exact original child coordinates and the canonical default insertion point.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CalculationChildren { pub existing:Option<usize>,pub insertion:usize,pub count:usize }

/// 🎯 Identifies the physical candidate; replacement still requires paid equality.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CalculationCandidate{NoChange,Insert(usize),Remove(usize),Compare(usize)}
impl CalculationChildren{
    /// 🧮 Selects the canonical branch after the caller validates the authored node.
    pub fn candidate(self,authored:bool,index:Option<usize>)->Result<CalculationCandidate,&'static str>{match(self.existing,authored){(None,false)=>Ok(CalculationCandidate::NoChange),(Some(index),false)=>Ok(CalculationCandidate::Remove(index)),(Some(index),true)=>Ok(CalculationCandidate::Compare(index)),(None,true)=>{let position=index.unwrap_or(self.insertion);if position>self.count{Err("workbook calculation properties position is out of bounds")}else{Ok(CalculationCandidate::Insert(position))}}}}
}

/// 🧭 Scans a fixed workbook root without allocating or retaining borrowed XML.
#[derive(Default)]
pub struct CalculationChildrenCursor {
    root:Option<usize>,name:WorksheetQualifiedNameCursor,namespace:WorksheetNamespaceCursor,
    dialect:u8,phase:u8,index:usize,existing:Option<usize>,insertion:Option<usize>,
}
impl CalculationChildrenCursor {
    /// 📍 Reports the original child currently being namespace-resolved.
    pub fn current_child_index(&self)->Option<usize>{(self.phase==3).then_some(self.index)}
    /// 🌐 Returns the proven workbook dialect after child discovery completes.
    pub fn spreadsheet_namespace(&self)->Option<&'static str>{if self.phase!=4{return None}match self.dialect{1=>Some(SML_NS),2=>Some(SML_NS_STRICT),_=>None}}
    /// ⏭ Examines at most the supplied name and namespace work; the caller authenticates and pays for the source.
    pub fn advance(&mut self,root:&XmlNode,maximum:usize)->Result<(usize,Option<CalculationChildren>),&'static str>{
        let identity=root as *const XmlNode as usize;
        if self.root.is_some_and(|previous|previous!=identity){return Err("workbook source changed")}
        let XmlNode::Element{name,children,..}=root else{return Err("missing workbook element")};
        if maximum==0{return Ok((0,None))}
        self.root=Some(identity);let mut used=0;
        while used<maximum {
            if self.phase==0 {
                let (work,done)=self.name.advance(name,maximum-used);used+=work;if !done{break}self.phase=1;
            }
            if self.phase==1 {
                let (prefix,local)=self.name.parts(name).ok_or("workbook root name changed")?;
                let ancestors=[root];let (work,done)=self.namespace.advance(&ancestors,prefix,maximum-used);used+=work;if !done{break}
                let uri=match self.namespace.namespace(&ancestors){Some(uri)=>uri,None if prefix.is_empty()=>"",None=>return Err("unbound workbook namespace prefix")};
                self.dialect=if local=="workbook"&&uri==SML_NS{1}else if local=="workbook"&&uri==SML_NS_STRICT{2}else{return Err("invalid workbook element")};
                self.name=Default::default();self.namespace=Default::default();self.phase=2;
            }
            if self.phase==2 {
                let Some(node)=children.get(self.index) else {self.phase=4;continue};
                let XmlNode::Element{name,..}=node else {self.index+=1;used+=1;continue};
                let (work,done)=self.name.advance(name,maximum-used);used+=work;if !done{break}self.phase=3;
            }
            if self.phase==3 {
                let node=children.get(self.index).ok_or("workbook children changed")?;
                let XmlNode::Element{name,..}=node else{return Err("workbook child changed")};
                let (prefix,local)=self.name.parts(name).ok_or("workbook child name changed")?;
                let ancestors=[root,node];let (work,done)=self.namespace.advance(&ancestors,prefix,maximum-used);used+=work;if !done{break}
                let uri=match self.namespace.namespace(&ancestors){Some(uri)=>uri,None if prefix.is_empty()=>"",None=>return Err("unbound workbook child namespace prefix")};
                if (self.dialect==1&&uri==SML_NS)||(self.dialect==2&&uri==SML_NS_STRICT) {
                    if local=="calcPr"&&self.existing.replace(self.index).is_some(){return Err("duplicate workbook calculation properties")}
                    if matches!(local,"oleSize"|"customWorkbookViews"|"pivotCaches"|"smartTagPr"|"smartTagTypes"|"webPublishing"|"fileRecoveryPr"|"webPublishObjects"|"extLst"){self.insertion.get_or_insert(self.index);}
                }
                self.index+=1;self.name=Default::default();self.namespace=Default::default();self.phase=2;
            }
            if self.phase==4{return Ok((used,Some(CalculationChildren{existing:self.existing,insertion:self.insertion.unwrap_or(children.len()),count:children.len()})))}
        }
        Ok((used,None))
    }
}

/// 🏷️ Validates an authored calculation-properties name against the proven workbook dialect.
pub struct CalculationAuthoredNameCursor{root:usize,authored:usize,dialect:&'static str,name:WorksheetQualifiedNameCursor,namespace:WorksheetNamespaceCursor,phase:u8}
impl CalculationAuthoredNameCursor{
    /// 📥 Binds the exact original root and authored node for an already proven dialect.
    pub fn new(root:&XmlNode,authored:&XmlNode,dialect:&'static str)->Result<Self,&'static str>{if dialect!=SML_NS&&dialect!=SML_NS_STRICT{return Err("invalid workbook element")}if !matches!(authored,XmlNode::Element{..}){return Err("expected a workbook calculation properties element")}Ok(Self{root:root as *const XmlNode as usize,authored:authored as *const XmlNode as usize,dialect,name:Default::default(),namespace:Default::default(),phase:0})}
    /// ⏭ Scans at most the supplied QName and namespace work.
    pub fn advance(&mut self,root:&XmlNode,authored:&XmlNode,maximum:usize)->Result<(usize,bool),&'static str>{if self.root!=root as *const XmlNode as usize||self.authored!=authored as *const XmlNode as usize{return Err("calculation authored source changed")}let XmlNode::Element{name,..}=authored else{return Err("expected a workbook calculation properties element")};let mut used=0;if self.phase==0{let(work,done)=self.name.advance(name,maximum);used+=work;if !done{return Ok((used,false))}self.phase=1}if self.phase==1{let(prefix,local)=self.name.parts(name).ok_or("calculation authored name changed")?;let ancestors=[root,authored];let(work,done)=self.namespace.advance(&ancestors,prefix,maximum-used);used+=work;if !done{return Ok((used,false))}let uri=match self.namespace.namespace(&ancestors){Some(uri)=>uri,None if prefix.is_empty()=>"",None=>return Err("unbound calculation properties namespace prefix")};if local!="calcPr"||uri!=self.dialect{return Err("expected a workbook calculation properties element")}self.phase=2}Ok((used,self.phase==2))}
}
