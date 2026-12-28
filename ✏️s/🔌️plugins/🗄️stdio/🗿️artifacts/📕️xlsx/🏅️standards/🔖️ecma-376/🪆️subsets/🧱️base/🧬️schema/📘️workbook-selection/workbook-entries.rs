//! 📘 Bounded enumeration of authored workbook sheet metadata.
use semio_s_artifact_stdio_xlsx_base_vocabulary::{WorksheetQualifiedNameCursor,WorksheetNamespaceCursor,revision::XmlNode};
use crate::WorksheetAttributeCursor;

const NAMESPACES:[&str;2]=["http://schemas.openxmlformats.org/spreadsheetml/2006/main","http://purl.oclc.org/ooxml/spreadsheetml/main"];
/// 🚦 One physical metadata entry is held until its consumer acknowledges it.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorkbookEntryStatus{Progress,Ready,Complete}
/// 📚 Enumerates one workbook root without allocating or retaining XML references.
#[derive(Default)]
pub struct WorkbookEntriesCursor{
    root:usize,phase:u8,root_name:WorksheetQualifiedNameCursor,root_namespace:WorksheetNamespaceCursor,
    name:WorksheetQualifiedNameCursor,namespace:WorksheetNamespaceCursor,attribute:WorksheetAttributeCursor,name_attribute:Option<WorksheetAttributeCursor>,
    child:usize,sheets:usize,sheet:usize,compared:usize,
}
impl WorkbookEntriesCursor{
    fn root<'a>(&self,root:&'a XmlNode)->Result<&'a XmlNode,&'static str>{if self.root!=0&&self.root!=std::ptr::from_ref(root) as usize{return Err("workbook entry root changed")}Ok(root)}
    fn sheets<'a>(&self,root:&'a XmlNode)->Result<&'a XmlNode,&'static str>{let XmlNode::Element{children,..}=root else{return Err("workbook root is not an element")};children.get(self.sheets).ok_or("workbook sheets missing")}
    fn reset_name(&mut self){self.name=Default::default();self.namespace=Default::default();self.compared=0}
    /// 📍 Borrows the authored entry and its relationship ID while the ready cursor is unchanged.
    pub fn entry<'a>(&self,root:&'a XmlNode)->Result<Option<(usize,&'a str,&'a str)>,&'static str>{
        let root=self.root(root)?;if self.phase!=10{return Ok(None)}let sheets=self.sheets(root)?;let XmlNode::Element{children,..}=sheets else{return Err("workbook sheets changed")};let sheet=children.get(self.sheet).ok_or("workbook sheet changed")?;
        let name=self.name_attribute.as_ref().and_then(|a|a.value(sheet)).ok_or("sheet name missing")?;let id=self.attribute.value(sheet).ok_or("sheet relationship ID missing")?;Ok(Some((self.sheet,name,id)))
    }
    /// 🧬 Borrows the validated original workbook namespace after root discovery.
    pub fn namespace<'a>(&self, root: &'a XmlNode) -> Result<Option<&'a str>, &'static str> {
        self.root(root)?;
        if self.phase < 2 { return Ok(None); }
        Ok(self.root_namespace.namespace(&[root]))
    }
    /// 🌳 Borrows the held entry and its exact original ancestors.
    pub fn entry_ancestors<'a>(&self, root: &'a XmlNode) -> Result<Option<(&'a XmlNode, &'a XmlNode, &'a XmlNode)>, &'static str> {
        let root = self.root(root)?;
        if self.phase != 10 { return Ok(None); }
        let sheets = self.sheets(root)?;
        let XmlNode::Element { children, .. } = sheets else { return Err("workbook sheets changed"); };
        let sheet = children.get(self.sheet).ok_or("workbook sheet changed")?;
        Ok(Some((root, sheets, sheet)))
    }
    /// ⏭ Performs at most one unit; the immutable root must stay at the same address.
    pub fn advance(&mut self,root:&XmlNode,grant:usize)->Result<(usize,WorkbookEntryStatus),&'static str>{
        use WorkbookEntryStatus as S;self.root(root)?;if self.phase==10{return Ok((0,S::Ready))}if self.phase==11{return Ok((0,S::Complete))}if grant==0{return Ok((0,S::Progress))}if self.root==0{self.root=std::ptr::from_ref(root) as usize;return Ok((1,S::Progress))}
        let XmlNode::Element{name:root_name,..}=root else{return Err("workbook root is not an element")};
        match self.phase{
            0=>{let(_,done)=self.root_name.advance(root_name,1);if done{self.phase=1}},
            1=>{let(prefix,local)=self.root_name.parts(root_name).ok_or("workbook name changed")?;let(_,done)=self.root_namespace.advance(&[root],prefix,1);if done{let uri=self.root_namespace.namespace(&[root]).or_else(||prefix.is_empty().then_some("")).ok_or("unbound workbook namespace")?;if local!="workbook"||!NAMESPACES.contains(&uri){return Err("invalid workbook root")}self.phase=2}},
            2|5=>{let parent=if self.phase==2{root}else{self.sheets(root)?};let XmlNode::Element{children,..}=parent else{return Err("workbook sheets changed")};let index=if self.phase==2{self.child}else{self.sheet};
                let Some(node)=children.get(index) else{if self.phase==2{return Err("workbook sheets missing")}self.phase=11;return Ok((1,S::Complete))};
                if let XmlNode::Element{name,..}=node{let(_,done)=self.name.advance(name,1);if done{self.phase+=1}}else if self.phase==2{self.child+=1}else{self.sheet+=1}},
            3|6=>{let parent=if self.phase==3{root}else{self.sheets(root)?};let XmlNode::Element{children,..}=parent else{return Err("workbook sheets changed")};let index=if self.phase==3{self.child}else{self.sheet};let node=children.get(index).ok_or("workbook child changed")?;let XmlNode::Element{name,..}=node else{return Err("workbook child changed")};
                let(prefix,local)=self.name.parts(name).ok_or("workbook child name changed")?;let ancestors=[root,parent,node];let scope=if self.phase==3{&ancestors[1..]}else{&ancestors[..]};let(_,done)=self.namespace.advance(scope,prefix,1);
                if done{let uri=self.namespace.namespace(scope).or_else(||prefix.is_empty().then_some("")).ok_or("unbound workbook child namespace")?;let expected=self.root_namespace.namespace(&[root]).unwrap_or("");
                    if local!=if self.phase==3{"sheets"}else{"sheet"}||uri.len()!=expected.len(){if self.phase==3{self.child+=1;self.phase=2}else{self.sheet+=1;self.phase=5}self.reset_name()}else{self.phase+=1;self.compared=0}}},
            4|7=>{let parent=if self.phase==4{root}else{self.sheets(root)?};let XmlNode::Element{children,..}=parent else{return Err("workbook sheets changed")};let index=if self.phase==4{self.child}else{self.sheet};let node=children.get(index).ok_or("workbook child changed")?;let scope=[root,parent,node];let scope=if self.phase==4{&scope[1..]}else{&scope[..]};let uri=self.namespace.namespace(scope).unwrap_or("");let expected=self.root_namespace.namespace(&[root]).unwrap_or("");
                if self.compared<uri.len(){if uri.as_bytes()[self.compared]!=expected.as_bytes()[self.compared]{if self.phase==4{self.child+=1;self.phase=2}else{self.sheet+=1;self.phase=5}self.reset_name()}else{self.compared+=1}}
                else if self.phase==4{self.sheets=self.child;self.phase=5;self.reset_name()}else{self.attribute=WorksheetAttributeCursor::new(false);self.phase=8}},
            8|9=>{let sheets=self.sheets(root)?;let XmlNode::Element{children,..}=sheets else{return Err("workbook sheets changed")};let sheet=children.get(self.sheet).ok_or("workbook sheet changed")?;let(_,done)=self.attribute.advance(&[root,sheets,sheet],1)?;if done{self.attribute.value(sheet).ok_or("sheet attribute missing")?;if self.phase==8{self.name_attribute=Some(self.attribute);self.attribute=WorksheetAttributeCursor::new(true);self.phase=9}else{self.phase=10;return Ok((1,S::Ready))}}},
            _=>return Err("invalid workbook entry state"),
        }Ok((1,S::Progress))
    }
    /// ➡️ Advances only after the current entry was consumed by its caller.
    pub fn acknowledge(&mut self,root:&XmlNode,grant:usize)->Result<bool,&'static str>{self.root(root)?;if self.phase!=10{return Err("workbook entry is not ready")}if grant==0{return Ok(false)}self.sheet+=1;self.name_attribute=None;self.attribute=WorksheetAttributeCursor::new(false);self.reset_name();self.phase=5;Ok(true)}
}
