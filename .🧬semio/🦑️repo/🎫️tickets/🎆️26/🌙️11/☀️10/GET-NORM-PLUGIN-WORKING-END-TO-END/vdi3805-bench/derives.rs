extern crate proc_macro; use proc_macro::TokenStream;
macro_rules! d {($($f:ident $n:ident),*)=>{$(#[proc_macro_derive($n, attributes(value,canonical_json,dsl,artifact_schema,state,derived,mutation_leaf,serde,native_owned))] pub fn $f(_: TokenStream)->TokenStream{TokenStream::new()})*}}
d!(a DslRecord,b DslScalar,c ArtifactSchema,g RetireOwned,h CanonicalJsonTree,i RetainedClone,j NativeReceive,k MutationLeaf);

use proc_macro::{TokenTree,Delimiter};
fn camel(s:&str)->String{let mut o=String::new();let mut up=false;for c in s.chars(){if c=='_'{up=true}else if up{o.extend(c.to_uppercase());up=false}else{o.push(c)}}let mut k=o.chars();k.next().map(|c|c.to_lowercase().collect::<String>()+k.as_str()).unwrap()}
fn split(t:TokenStream)->Vec<Vec<TokenTree>>{let mut out=vec![vec![]];let mut depth=0;for x in t{let s=x.to_string();if s=="<"{depth+=1}if s==">"{depth-=1}if s==","&&depth==0{out.push(vec![])}else{out.last_mut().unwrap().push(x)}}out.retain(|v|!v.is_empty());out}
fn strip(v:Vec<TokenTree>)->Vec<TokenTree>{let mut o=vec![];let mut i=0;while i<v.len(){let s=v[i].to_string();if s=="#"{i+=2;continue}if s=="pub"{i+=1;if let Some(TokenTree::Group(_))=v.get(i){i+=1}continue}o.push(v[i].clone());i+=1}o}
struct Item{kind:String,name:String,body:Option<(Delimiter,TokenStream)>}
fn item(t:TokenStream)->Item{let v=strip(t.into_iter().collect());let body=v.iter().find_map(|x|if let TokenTree::Group(g)=x{Some((g.delimiter(),g.stream()))}else{None});Item{kind:v[0].to_string(),name:v[1].to_string(),body}}
fn code(t:TokenStream,ser:bool)->TokenStream{let it=item(t);let n=&it.name;let (dl,b)=it.body.unwrap();let v="::semio_framework_value";
let body=if it.kind=="struct"{if dl==Delimiter::Parenthesis{if ser{format!("{v}::ToValue::to_value(&self.0)")}else{format!("Ok({n}({v}::FromValue::from_value(v)?))")}}else{
 let f:Vec<String>=split(b).into_iter().map(|x|strip(x)[0].to_string()).collect();
 if ser{format!("{v}::DslValue::Object(vec![{}])",f.iter().map(|f|format!("(\"{}\".to_string(),{v}::ToValue::to_value(&self.{f}))",camel(f))).collect::<Vec<_>>().join(","))}
 else{format!("Ok({n}{{{}}})",f.iter().map(|f|format!("{f}: {v}::field(&v,\"{}\")?",camel(f))).collect::<Vec<_>>().join(","))}}}
else{let vs:Vec<Vec<TokenTree>>=split(b).into_iter().map(strip).collect();let tagged=vs.iter().any(|x|x.len()>1&&matches!(&x[1],TokenTree::Group(_)));
 let arms=vs.iter().map(|x|{let k=x[0].to_string();let c=camel(&k);match(tagged,ser){(true,true)=>format!("{n}::{k}(a)=>{v}::tag(\"{c}\",{v}::ToValue::to_value(a)),"),(true,false)=>format!("Some(\"{c}\")=>Ok({n}::{k}({v}::FromValue::from_value(v.clone())?)),"),(false,true)=>format!("{n}::{k}=>{v}::DslValue::String(\"{c}\".into()),"),(false,false)=>format!("Some(\"{c}\")=>Ok({n}::{k}),")}}).collect::<String>();
 if ser{format!("match self{{{arms}}}")}else if tagged{format!("match v.get(\"kind\").and_then(|k|k.as_str()){{{arms}_=>Err({v}::ValueError)}}")}else{format!("match v.as_str(){{{arms}_=>Err({v}::ValueError)}}")}};
if ser{format!("impl {v}::ToValue for {n}{{fn to_value(&self)->{v}::DslValue{{{body}}}}}")}else{format!("impl {v}::FromValue for {n}{{fn from_value(v: {v}::DslValue)->Result<Self,{v}::ValueError>{{{body}}}}}")}.parse().unwrap()}
#[proc_macro_derive(ToValue,attributes(value))] pub fn tv(t:TokenStream)->TokenStream{code(t,true)}
#[proc_macro_derive(FromValue,attributes(value))] pub fn fv(t:TokenStream)->TokenStream{code(t,false)}
