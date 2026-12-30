import {mkdir} from "node:fs/promises";
import {homedir} from "node:os";
import {join,resolve} from "node:path";
const [file,cut,ticket]=process.argv.slice(2);
const base=file.split("/🎭️modes/")[0];
const fixture=await Bun.file(join(base,"🧪️tests","🧫️fixtures","threaded-comment-preview.json")).json();
const output=resolve(ticket,"🗑️generated","thread-preview-source");
await mkdir(output,{recursive:true});
const str=s=>JSON.stringify(s);
const vec=items=>`vec![${items.join(",")}]`;
const node=(kind,attrs,children=[])=>`node(${str(kind)},&[${Object.entries(attrs).map(([k,v])=>`(${str(k)},${str(v)})`).join(",")}],${vec(children)})`;
const guid=n=>`{00000000-0000-0000-0000-${n.toString(16).padStart(12,"0")}}`;
const people=node("personList",{},fixture.people.map(p=>node("person",{id:p.id,displayName:p.name})));
const fixtureCases=fixture.cases.map(item=>{
    const records=item.messages.map(m=>{
        const attr={id:guid(m.id),personId:fixture.people[m.person]?.id??guid(999)};
        if (m.parent!==undefined) attr.parentId=guid(m.parent);
        if (m.ref!==undefined) attr.ref=m.ref;
        if (m.done!==undefined) attr.done=String(m.done);
        return node("threadedComment",attr,m.text===undefined?[]:[node("text",{},[`text(${str(m.text)})`])]);
    });
    const tree=node("ThreadedComments",{},records);
    const expected=vec(item.expected.map(x=>`(${x.map(str).join(",")})`));
    return `check(&${tree},&people,&[${item.hiddenRows}],&[${item.hiddenColumns}],${expected},${str(item.id)});`;
});
const ports=`
#![allow(dead_code)]
mod smoke {
use std::collections::{BTreeMap,BTreeSet};
type Point=(u32,u32);
#[derive(Clone,Copy)] enum Locale {En,De}
struct XmlNode { name:&'static str, attrs:Vec<(&'static str,&'static str)>, children:Vec<XmlNode>, data:&'static str }
fn node(name:&'static str, attrs:&[(&'static str,&'static str)], children:Vec<XmlNode>)->XmlNode { XmlNode{name,attrs:attrs.to_vec(),children,data:""} }
fn text(data:&'static str)->XmlNode { XmlNode{name:"",attrs:vec![],children:vec![],data} }
fn children(node:&XmlNode)->&[XmlNode] { &node.children }
fn element_matches(node:&XmlNode,_:&[(String,String)],_:&[&str],name:&str)->Result<bool,()> { Ok(node.name==name) }
fn namespace_scope_for<'a>(scope:&'a [(String,String)],_:&XmlNode)->&'a [(String,String)] { scope }
fn attribute_value<'a>(node:&'a XmlNode,_:&[(String,String)],_:&[&str],part:&str)->Result<Option<&'a str>,()> {
    Ok(node.attrs.iter().find(|(name,_)|*name==part).map(|(_,value)|*value))
}
fn one_child<'a,'b>(node:&'a XmlNode,scope:&'b [(String,String)],_:&str,name:&str)->Option<(&'a XmlNode,&'b [(String,String)])> {
    let mut items=node.children.iter().filter(|x|x.name==name);
    let first=items.next()?;
    items.next().is_none().then_some((first,scope))
}
fn bounded_text(_: &XmlNode)->bool { true }
fn append_escaped_cell_text(nodes:&[XmlNode],out:&mut String) { for node in nodes {out.push_str(node.data)} }
fn decode_cell_text(s:&str)->String {s.into()}
fn display(s:&str,n:usize)->String {s.chars().take(n).collect()}
fn point(reference:&str)->Option<Point> {
    let count=reference.bytes().take_while(u8::is_ascii_uppercase).count();
    let (letters,number)=reference.split_at(count);
    let column=letters.bytes().fold(0u32,|n,letter|n*26+u32::from(letter-b'A'+1));
    Some((number.parse().ok()?,column.checked_sub(1)?))
}
fn column_letter(column:u32)->String {char::from(b'A'+u8::try_from(column).unwrap()).into()}
fn check(tree:&XmlNode,people:&XmlNode,rows:&[u32],columns:&[u32],expected:Vec<(&str,&str,&str,&str)>,case:&str) {
    let result=project(tree,Some(people),|(r,c)| !rows.contains(&r) && !columns.contains(&c));
    let actual:Vec<_>=result.items.iter().map(|((row,column),author,role,text)| {
        let role=match role {Role::Open=>"open",Role::Resolved=>"resolved",Role::Reply=>"reply"};
        (format!("{}{row}",column_letter(*column)),author.unwrap_or(""),role,text.as_str())
    }).collect();
    let actual:Vec<_>=actual.iter().map(|(a,b,c,d)|(a.as_str(),*b,*c,*d)).collect();
    assert_eq!(actual,expected,"{case}");
    println!("{case}");
}
pub fn run() { let people=${people}; ${fixtureCases.join("\n")} }
`;
const compiler=join(homedir(),".local","bin",process.platform==="win32"?"rustc.exe":"rustc");
for (const [label,input,green] of [["sealed-before",join(cut,file),false],["live-after",file,true]]) {
    const source=await Bun.file(input).text();
    const start=source.indexOf("const THREAD_NS:");
    const end=source.indexOf("pub(super) fn previews");
    if(start<0 || end<=start) throw Error("missing extraction boundary");
    const file=join(output,label+".rs"),binary=join(output,label+(process.platform==="win32"?".exe":""));
    await Bun.write(file,ports+source.slice(start,end)+"\n}\nfn main(){smoke::run()}\n");
    const compilation=Bun.spawnSync([compiler,"--edition=2024","--crate-name",label.replaceAll("-","_"),file,"-o",binary]);
    if(compilation.exitCode!==0) throw Error(compilation.stderr.toString());
    const run=Bun.spawnSync([binary]);
    const stdout=run.stdout.toString();
    const stderr=run.stderr.toString();
    if(green ? run.exitCode!==0 || stdout.trim().split("\n").length!==3 : run.exitCode===0 || !stderr.includes("textless-heads-do-not-hide-replies-or-authorize-ambiguous-cells")) throw Error(label+" "+stdout+" "+stderr);
    console.log(label,green?"passed all fixture cases":"reproduced expected failure after first two cases",stdout.trim());
}
