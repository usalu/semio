//! 🔎 One-unit SpreadsheetML literal cell decoding.
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetQualifiedNameCursor,WorksheetNamespaceCursor,revision::{XmlNode,XmlRevisionView,MaterializedRevisionView}};

/// 🚦 Literal results require an independent array-membership proof.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum LiteralStatus { Progress, Number(f64), Boolean(bool), Empty, Error(&'static str), Unresolved, Unsupported }
/// 📄 Retains only fixed state and a bounded text buffer over the original worksheet.
pub struct LiteralCellCursor {
    path:[usize;3],phase:u8,kind:u8,index:usize,value:Option<usize>,text_index:usize,text_offset:usize,len:usize,
    name:WorksheetQualifiedNameCursor,namespace:WorksheetNamespaceCursor,attribute_name:WorksheetQualifiedNameCursor,attribute_index:usize,compared:usize,
    bytes:[u8;64],status:LiteralStatus,
}
impl LiteralCellCursor {
    /// 🌱 Binds a physical cell path; the caller authenticates the original worksheet.
    pub fn new(path:[usize;3])->Self{Self{path,phase:0,kind:0,index:0,value:None,text_index:0,text_offset:0,len:0,name:Default::default(),namespace:Default::default(),attribute_name:Default::default(),attribute_index:0,compared:0,bytes:[0;64],status:LiteralStatus::Progress}}
    /// 📍 Reports the provisional literal or dependency refusal.
    pub fn status(&self)->LiteralStatus{self.status}
    fn next(&mut self){self.index+=1;self.phase=1;self.name=Default::default();self.namespace=Default::default();self.compared=0}
    pub fn advance(&mut self,root:&XmlNode,expected:&str)->Result<(),&'static str>{
        self.advance_in(&MaterializedRevisionView::new(root),expected)
    }
    /// 🌳 Decodes the effective node sequence shared with worksheet revision hashing.
    pub fn advance_in<V:XmlRevisionView>(&mut self,view:&V,expected:&str)->Result<(),&'static str>{
        let root_handle=view.root();let root=view.header(root_handle).0;
        if !matches!(root,XmlNode::Element{..}){return Err("reference worksheet changed")}
        let data_handle=view.child(root_handle,self.path[0]).ok_or("reference sheetData changed")?;let data=view.header(data_handle).0;
        if !matches!(data,XmlNode::Element{..}){return Err("reference sheetData changed")}
        let row_handle=view.child(data_handle,self.path[1]).ok_or("reference row changed")?;let row=view.header(row_handle).0;
        if !matches!(row,XmlNode::Element{..}){return Err("reference row changed")}
        let cell_handle=view.child(row_handle,self.path[2]).ok_or("reference cell changed")?;let cell=view.header(cell_handle).0;
        if !matches!(cell,XmlNode::Element{..}){return Err("reference cell changed")}
        if self.phase==0 {
            let XmlNode::Element{attrs,..}=cell else{return Err("reference cell changed")};
            let Some(attr)=attrs.get(self.attribute_index) else{self.phase=1;return Ok(())};
            let (_,done)=self.attribute_name.advance(&attr.name,1);
            if done {
                if self.attribute_name.is_unprefixed()&&attr.name=="t" {
                    self.kind=match attr.value.as_str(){"n"=>0,"e"=>1,"b"=>2,_=>3};self.phase=1;
                }else{self.attribute_index+=1;self.attribute_name=Default::default()}
            }
            return Ok(())
        }
        if self.phase==1 {
            let Some(child)=view.child(cell_handle,self.index) else {self.phase=5;return Ok(())};let node=view.header(child).0;
            if !matches!(node,XmlNode::Element{..}){self.next();return Ok(())}
            self.phase=2;return Ok(())
        }
        if (2..=4).contains(&self.phase) {
            let child=view.child(cell_handle,self.index).ok_or("reference cell child changed")?;let node=view.header(child).0;
            let XmlNode::Element{name,..}=node else{return Err("reference cell child changed")};
            let scope=[root,data,row,cell,node];
            if self.phase==2 {let (_,done)=self.name.advance(name,1);if done{self.phase=3}return Ok(())}
            let (prefix,local)=self.name.parts(name).ok_or("reference child name changed")?;
            if self.phase==3 {
                let (_,done)=self.namespace.advance(&scope,prefix,1);
                if done {let ns=self.namespace.namespace(&scope).or_else(||prefix.is_empty().then_some("")).ok_or("unbound reference child prefix")?;if (local=="f"||local=="v")&&ns.len()==expected.len(){self.phase=4}else{self.next()}}
                return Ok(())
            }
            let ns=self.namespace.namespace(&scope).unwrap_or("");
            if self.compared<ns.len(){if ns.as_bytes()[self.compared]!=expected.as_bytes()[self.compared]{self.next();return Ok(())}self.compared+=1;return Ok(())}
            if local=="f"{self.status=LiteralStatus::Unresolved}else{if self.value.is_none(){self.value=Some(self.index)}self.next()}
            return Ok(())
        }
        if self.phase==5 {
            if self.kind==3{self.status=LiteralStatus::Unsupported;return Ok(())}
            let Some(index)=self.value else{self.status=if self.kind==0{LiteralStatus::Empty}else if self.kind==2{LiteralStatus::Boolean(false)}else{LiteralStatus::Unsupported};return Ok(())};
            let value=view.child(cell_handle,index).ok_or("reference value changed")?;
            if !matches!(view.header(value).0,XmlNode::Element{..}){return Err("reference value changed")}
            let Some(text)=view.child(value,self.text_index) else{self.phase=6;return Ok(())};let node=view.header(text).0;
            match node {
                XmlNode::Text{text}|XmlNode::CData{text}=>{
                    if let Some(byte)=text.as_bytes().get(self.text_offset){if self.len==self.bytes.len(){self.status=LiteralStatus::Unsupported}else{self.bytes[self.len]=*byte;self.len+=1;self.text_offset+=1}}
                    else{self.text_index+=1;self.text_offset=0}
                }
                _=>{self.text_index+=1;self.text_offset=0}
            }
            return Ok(())
        }
        if self.phase==6 {
            let text=std::str::from_utf8(&self.bytes[..self.len]).map_err(|_|"reference value text changed")?;
            self.status=match self.kind {
                0=>text.trim().parse::<f64>().ok().filter(|n|n.is_finite()).map(|n|LiteralStatus::Number(n)).unwrap_or(LiteralStatus::Unsupported),
                1=>["#DIV/0!","#N/A","#NAME?","#NULL!","#NUM!","#REF!","#VALUE!"].into_iter().find(|literal|literal.eq_ignore_ascii_case(text)).map(|literal|LiteralStatus::Error(literal)).unwrap_or(LiteralStatus::Unsupported),
                2=>LiteralStatus::Boolean(text.trim()=="1"||text.trim().eq_ignore_ascii_case("true")),
                _=>LiteralStatus::Unsupported,
            };return Ok(())
        }
        Err("invalid reference literal phase")
    }
 }
