//! 🧮 Bounded physical worksheet formula classification.
use crate::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor,revision::{XmlNode,XmlRevisionView}};

/// 🏷️ Physical formula shape; shared formulas still require index resolution and translation.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FormulaCellKind{Scalar,Ordinary,Array,SharedMaster,SharedFollower,SharedUnindexed,Other}
/// 🧮 Classifies one cell against a caller-authenticated immutable revision.
#[derive(Default)]
pub struct FormulaScan{child:usize,phase:u8,compared:usize,attribute:usize,attribute_phase:u8,text:usize,kind:u8,index:bool,index_attribute:Option<usize>,seen_type:bool,content:bool,name:WorksheetQualifiedNameCursor,namespace:WorksheetNamespaceCursor,attribute_name:WorksheetQualifiedNameCursor,attribute_namespace:WorksheetNamespaceCursor,result:Option<FormulaCellKind>}
impl FormulaScan{
    /// ✅ Returns the completed formula classification.
    pub fn result(&self)->Option<FormulaCellKind>{self.result}
    /// 🔢 Borrows the authored shared formula index.
    pub fn index_in<'a,V:XmlRevisionView>(&self,view:&'a V,path:[usize;3])->Result<Option<&'a str>,&'static str>{
        let mut node=view.root();for index in path{node=view.child(node,index).ok_or("formula cell path changed")?}node=view.child(node,self.child).ok_or("formula child changed")?;let XmlNode::Element{attrs,..}=view.header(node).0 else{return Err("formula element changed")};Ok(self.index_attribute.and_then(|index|attrs.get(index)).map(|attr|attr.value.as_str()))
    }
    /// 📜 Borrows one authored formula text fragment.
    pub fn text_in<'a,V:XmlRevisionView>(&self,view:&'a V,path:[usize;3],index:usize)->Result<Option<Option<&'a str>>,&'static str>{
        let mut node=view.root();for index in path{node=view.child(node,index).ok_or("formula cell path changed")?}node=view.child(node,self.child).ok_or("formula child changed")?;Ok(view.child(node,index).map(|child|match view.header(child).0{XmlNode::Text{text}|XmlNode::CData{text}=>Some(text.as_str()),_=>None}))
    }
    fn next(&mut self){let child=self.child+1;*self=Self{child,..Default::default()}}
    /// ⏭️ Advances one bounded formula classification unit.
    pub fn advance<V:XmlRevisionView>(&mut self,view:&V,path:[usize;3],expected:&str)->Result<(),&'static str>{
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::revision::MaterializedRevisionView;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

    #[test]
    fn formula_classification_matches_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/formula-classifier.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let xml = format!("<worksheet xmlns=\"{}\"><sheetData><row>{}</row></sheetData></worksheet>", case["namespace"].as_str().unwrap(), case["cell"].as_str().unwrap());
            let doc = xml_document_from_text(&xml).unwrap();
            let root = doc.root.as_ref().unwrap();
            let view = MaterializedRevisionView::new(root);
            let mut scan = FormulaScan::default();
            for _ in 0..10_000 {
                if scan.result().is_some() { break; }
                scan.advance(&view, [0, 0, 0], case["namespace"].as_str().unwrap()).unwrap();
            }
            assert_eq!(format!("{:?}", scan.result().expect("formula classification completes")), case["kind"].as_str().unwrap(), "{}", case["name"]);
        }
    }
    #[test]
    fn staged_array_formula_is_classified_through_overlay() {
        use crate::revision::{WorksheetChildInsertion, WorksheetInsertionView};
        let root = xml_document_from_text("<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData><row/></sheetData></worksheet>").unwrap();
        let cell = xml_document_from_text("<c><f t=\"array\">1+2</f></c>").unwrap();
        let view = WorksheetInsertionView::new(root.root.as_ref().unwrap(), cell.root.as_ref().unwrap(), WorksheetChildInsertion::Cell { sheet_data: 0, row: 0, cell: 0 }).unwrap();
        let mut scan = FormulaScan::default();
        for _ in 0..10_000 { if scan.result().is_some() { break; } scan.advance(&view, [0, 0, 0], crate::SML_NS).unwrap(); }
        assert_eq!(scan.result(), Some(FormulaCellKind::Array));
    }

}
