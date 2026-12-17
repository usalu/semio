//! 🧵️ Incremental selection of original rich-string text groups.
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use crate::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor};

/// 📍️ An original direct text child or text child of one direct run.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RichTextPath { Direct(usize), Run(usize,usize) }

/// ⏭️ A bounded selection turn and its original text-group result.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RichTextTurn { Pending, Text(RichTextPath), Done }

/// 🧵️ Traverses the unchanged original rich-string element in document order.
#[derive(Default)]
pub struct RichTextCursor {
    child:usize, run_child:Option<usize>, phase:u8, name:WorksheetQualifiedNameCursor,
    namespace:WorksheetNamespaceCursor, uri_offset:usize, uri_equal:bool, done:bool,
}
impl RichTextCursor {
    /// 🚶️ Examines at most the granted child visits, name bytes, namespace work and URI bytes.
    pub fn advance(&mut self,ancestors:&[&XmlNode],expected:&str,maximum_work:usize)->Result<(usize,RichTextTurn),&'static str>{
        let Some(&root)=ancestors.last() else{return Err("rich string ancestors are empty")};
        let XmlNode::Element{children,..}=root else{return Err("rich string root is not an element")};
        if self.done{return Ok((0,RichTextTurn::Done));}
        let mut used=0;
        while used<maximum_work {
            if self.child>=children.len(){self.done=true;return Ok((used,RichTextTurn::Done));}
            let outer=children.get(self.child).ok_or("rich string children changed")?;
            let inner=match self.run_child {
                None=>outer,
                Some(index)=>{
                    let XmlNode::Element{children:run,..}=outer else{return Err("rich string run changed")};
                    if index>=run.len(){self.child+=1;self.run_child=None;self.reset();used+=1;continue;}
                    run.get(index).ok_or("rich string run children changed")?
                }
            };
            if self.phase==0 {
                used+=1;
                if !matches!(inner,XmlNode::Element{..}){self.next();continue;}
                self.phase=1;
                if used==maximum_work{break;}
            }
            let XmlNode::Element{name,..}=inner else{return Err("rich string child changed")};
            if self.phase==1 {
                let (work,done)=self.name.advance(name,maximum_work-used);used+=work;
                if !done{break;} self.phase=2;
            }
            let (prefix,local)=self.name.parts(name).ok_or("rich string name changed")?;
            let in_run=self.run_child.is_some();
            let depth=ancestors.len()+if in_run{2}else{1};
            let scope=|index|if index<ancestors.len(){ancestors.get(index).copied()}else if index==ancestors.len(){Some(outer)}else if index==ancestors.len()+1&&in_run{Some(inner)}else{None};
            if self.phase==2 {
                let (work,done)=self.namespace.advance_in(depth,&scope,prefix,maximum_work-used);used+=work;
                if !done{break;}
                let uri=match self.namespace.namespace_in(&scope){Some(uri)=>uri,None if prefix.is_empty()=>"",None=>return Err("unbound XML namespace prefix in rich string")};
                self.uri_equal=uri.len()==expected.len();self.phase=3;
            }
            if self.phase==3 {
                let uri=self.namespace.namespace_in(&scope).unwrap_or("");
                while used<maximum_work&&self.uri_equal&&self.uri_offset<uri.len(){
                    self.uri_equal=uri.as_bytes()[self.uri_offset]==expected.as_bytes()[self.uri_offset];
                    self.uri_offset+=1;used+=1;
                }
                if self.uri_equal&&self.uri_offset<uri.len(){break;}
                let matched=self.uri_equal;
                if matched&&local=="t" {
                    let path=match self.run_child{Some(index)=>RichTextPath::Run(self.child,index),None=>RichTextPath::Direct(self.child)};
                    self.next();return Ok((used,RichTextTurn::Text(path)));
                }
                if matched&&local=="r"&&self.run_child.is_none(){self.run_child=Some(0);self.reset();continue;}
                self.next();
            }
        }
        Ok((used,RichTextTurn::Pending))
    }
    fn reset(&mut self){self.phase=0;self.name=WorksheetQualifiedNameCursor::default();self.namespace=WorksheetNamespaceCursor::default();self.uri_offset=0;self.uri_equal=false;}
    fn next(&mut self){if let Some(index)=self.run_child.as_mut(){*index+=1;}else{self.child+=1;}self.reset();}
}
