use std::fmt::Write;
extern crate self as semio_s_artifact_stdio_xml;
pub mod schema { pub mod snapshot {
 #[derive(Clone,Debug)] pub struct XmlAttr{pub name:String,pub value:String}
 #[derive(Clone,Debug)] pub enum XmlNode{Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},Text{text:String}}
}}
use schema::snapshot::{XmlNode,XmlAttr};
#[path="__QUALIFIED__"] mod qualified;
pub use qualified::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor};
#[path="__CURSOR__"] mod candidate;
use candidate::{RichTextCursor,RichTextPath,RichTextTurn};
fn attr(name:&str,value:&str)->XmlAttr{XmlAttr{name:name.into(),value:value.into()}}
fn el(name:&str,attrs:Vec<XmlAttr>,children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs,children}}
fn txt(s:&str)->XmlNode{XmlNode::Text{text:s.into()}}
fn group(root:&str)->XmlNode{
 el(root,vec![attr("xmlns","urn:s"),attr("xmlns:x","urn:s"),attr("xmlns:f","urn:f")],vec![
  el("t",vec![],vec![txt("A")]),
  el("r",vec![],vec![el("t",vec![],vec![txt("B")]),el("f:t",vec![],vec![txt("X")]),el("x:t",vec![],vec![txt("C")])]),
  el("rPh",vec![],vec![el("t",vec![],vec![txt("P")])]),
  el("x:t",vec![],vec![txt("D")]),
  el("r",vec![attr("xmlns","urn:f")],vec![el("t",vec![],vec![txt("E")]),el("x:t",vec![],vec![txt("F")])]),
  el("f:r",vec![],vec![el("t",vec![],vec![txt("G")])]),
  el("r",vec![],vec![el("rPh",vec![],vec![el("t",vec![],vec![txt("H")])]),el("t",vec![attr("xmlns","urn:f")],vec![txt("I")]),el("t",vec![],vec![txt("J")])])
 ])
}
fn run(node:&XmlNode,budget:usize)->(String,usize){
 let mut c=RichTextCursor::default();let mut out=String::new();let mut turns=0;
 loop {turns+=1;assert!(turns<10000);let (n,res)=c.advance(&[node],"urn:s",budget).unwrap();assert!(n<=budget);
  match res{RichTextTurn::Pending=>assert!(n>0),RichTextTurn::Done=>return(out,turns),RichTextTurn::Text(p)=>match p{RichTextPath::Direct(i)=>write!(out,"D{};",i).unwrap(),RichTextPath::Run(i,j)=>write!(out,"R{},{};",i,j).unwrap()}}
 }
}
fn main(){
 for name in ["is","si"] {let node=group(name);let expected=run(&node,10000).0;for n in [1,2,7] {let (paths,turns)=run(&node,n);assert_eq!(paths,expected);println!("{} {} {} {}",name,n,turns,paths)}}
 let unbound=el("is",vec![],vec![el("bad:t",vec![],vec![])]);
 let mut c=RichTextCursor::default();loop{match c.advance(&[&unbound],"urn:s",1){Err(_)=>break,Ok((_,RichTextTurn::Done))=>panic!("unbound accepted"),_=>{}}}
 let node=group("is");let mut c=RichTextCursor::default();assert_eq!(c.advance(&[&node],"urn:s",0).unwrap(),(0,RichTextTurn::Pending));
}
