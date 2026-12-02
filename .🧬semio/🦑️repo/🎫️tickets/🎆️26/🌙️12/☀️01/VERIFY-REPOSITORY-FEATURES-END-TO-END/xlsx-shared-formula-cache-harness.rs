#![allow(dead_code)]
use std::{cell::Cell,collections::HashMap};
#[derive(Clone,Debug,PartialEq,Eq)] struct XmlAttr { name:String, value:String }
#[derive(Clone,Debug,PartialEq,Eq)] enum XmlNode { Element { name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode> }, Text { text:String } }
#[derive(Clone,Debug,PartialEq,Eq)] enum XlsxCellValue { Formula { expr:String,cached:Option<Box<String>> }, Other }
struct XlsxSnapshot { root:XmlNode, shared:Option<usize> }
struct Table { positions:Vec<()> }
#[derive(Clone)] struct WorksheetCellRef<'a> { path:Vec<usize>,row:u32,col:u32,node:&'a XmlNode,scope:Vec<(String,String)>,namespace:String }
type SharedFormulas=HashMap<String,String>;
thread_local! { static REFS:Cell<usize>=const{Cell::new(0)};static MASTERS:Cell<usize>=const{Cell::new(0)};static TABLE:Cell<usize>=const{Cell::new(0)}; }
fn reset(){REFS.set(0);MASTERS.set(0);TABLE.set(0)}
fn counts()->(usize,usize,usize){(REFS.get(),MASTERS.get(),TABLE.get())}
fn attr<'a>(attrs:&'a [XmlAttr],name:&str)->Option<&'a str>{attrs.iter().find(|a|a.name==name).map(|a|a.value.as_str())}
fn attribute_value<'a>(node:&'a XmlNode,_:&[(String,String)],_:&[&str],name:&str)->Result<Option<&'a str>,String>{let XmlNode::Element{attrs,..}=node else{return Ok(None)};if attr(attrs,"type-error").is_some(){return Err("type".into())}Ok(attr(attrs,name))}
fn part_root<'a>(snapshot:&'a XlsxSnapshot,_:&str)->Result<&'a XmlNode,String>{Ok(&snapshot.root)}
fn shared_strings(snapshot:&XlsxSnapshot)->Result<Table,String>{TABLE.set(TABLE.get()+1);snapshot.shared.map(|n|Table{positions:vec![();n]}).ok_or_else(||"missing table".into())}
fn worksheet_cell_refs(root:&XmlNode)->Result<Vec<WorksheetCellRef<'_>>,String>{REFS.set(REFS.get()+1);let XmlNode::Element{children,..}=root else{return Err("root".into())};Ok(children.iter().enumerate().map(|(i,node)|WorksheetCellRef{path:vec![i],row:(i+1) as u32,col:1,node,scope:vec![],namespace:"s".into()}).collect())}
fn shared_formula_index(children:&[XmlNode],_:&[(String,String)],_:&str)->Result<Option<String>,String>{for node in children{if let XmlNode::Element{name,attrs,..}=node {if name!="f"{continue}if attr(attrs,"index-error").is_some(){return Err("index".into())}return Ok(attr(attrs,"si").map(str::to_string))}}Ok(None)}
fn first_text(children:&[XmlNode],name:&str)->Option<String>{for node in children{if let XmlNode::Element{name:n,children,..}=node{if n==name{return Some(children.iter().filter_map(|n|if let XmlNode::Text{text}=n{Some(text.as_str())}else{None}).collect())}}}None}
fn shared_formula_masters(refs:&[WorksheetCellRef<'_>])->Result<SharedFormulas,String>{MASTERS.set(MASTERS.get()+1);let mut out=HashMap::new();for cell in refs{let XmlNode::Element{children,..}=cell.node else{continue};if let Some(index)=shared_formula_index(children,&cell.scope,&cell.namespace)?{let text=first_text(children,"f").unwrap_or_default();if !text.is_empty(){out.entry(index).or_insert(text);}}}Ok(out)}
fn extract_cell_value(children:&[XmlNode],scope:&[(String,String)],namespace:&str,_:Option<&str>,_:usize,_:&str,masters:&SharedFormulas,_:Option<(u32,u32)>)->Result<XlsxCellValue,String>{let Some(mut expr)=first_text(children,"f") else{return Ok(XlsxCellValue::Other)};if expr.is_empty(){if let Some(index)=shared_formula_index(children,scope,namespace)?{expr=masters.get(&index).cloned().unwrap_or_default()}}Ok(XlsxCellValue::Formula{expr,cached:first_text(children,"v").map(Box::new)})}
fn namespace_scope(parent:&[(String,String)],_:&XmlNode)->Vec<(String,String)>{parent.to_vec()}
fn element_matches(node:&XmlNode,_:&[(String,String)],_:&[&str],expected:&str)->Result<bool,String>{Ok(matches!(node,XmlNode::Element{name,..} if name==expected))}
/* VALUE */
/* ORIGINAL */
/* CACHED */
#[cfg(test)] mod tests {
    use super::*;
    fn text(value:&str)->XmlNode{XmlNode::Text{text:value.into()}}
    fn el(name:&str,attrs:Vec<XmlAttr>,children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs,children}}
    fn attr(name:&str,value:&str)->XmlAttr{XmlAttr{name:name.into(),value:value.into()}}
    #[test] fn compares_actual_extracted_original_and_cache_on_neutral_cases(){
        for record in include_str!("shared-formula-cache.tsv").lines(){let f:Vec<_>=record.split('\t').collect();let anchor:usize=f[1].parse().unwrap();let target=f[2];let shared=if f[3]=="="{None}else{Some(f[3].parse().unwrap())};let cells:Vec<_>=f[4].split(';').map(|cell|{let v:Vec<_>=cell.split(',').collect();let formula=if v[1]=="="{vec![]}else{vec![text(v[1])]};let mut children=vec![el(if v[5]=="1"{"x:f"}else{"f"},if v[4]=="1"{vec![attr("si",v[0]),attr("index-error","1")]}else{vec![attr("si",v[0])]},formula)];if v[2]!="="{children.push(el("v",vec![],vec![text(v[2])]))}el("c",if v[3]=="1"{vec![attr("type-error","1")]}else{vec![]},children)}).collect();let snapshot=XlsxSnapshot{root:el("worksheet",vec![],cells),shared};
            reset();let original=original_dependents(&snapshot,"sheet",target,&[anchor]);let original_count=counts();reset();let cached=cached_dependents(&snapshot,"sheet",target,&[anchor]);let cached_count=counts();assert_eq!(original,cached,"{}",f[0]);
            match original{Err(error)=>assert_eq!(error,f[5],"{}",f[0]),Ok(values)=>{assert_eq!(f[5],"ok");let actual:Vec<_>=values.iter().map(|(_,_,_,value)|match value{XlsxCellValue::Formula{expr,cached}=>format!("{}|{}",expr,cached.as_deref().map_or("",String::as_str)),_=>panic!("formula")}).collect();let expected:Vec<_>=if f[6]=="-"{vec![]}else{f[6].split(';').map(str::to_string).collect()};assert_eq!(actual,expected,"{}",f[0]);let matches:usize=f[7].parse().unwrap();assert_eq!(original_count,(1+matches,matches,matches),"original {}",f[0]);assert_eq!(cached_count,(1,usize::from(matches>0),usize::from(matches>0)),"cached {}",f[0]);}}
        }
    }
}
