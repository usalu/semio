import {mkdirSync,mkdtempSync,realpathSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {PROFILES,cleanup,findRoot,measure,toolchainVersion,type Crate,type Row,compact,type Variant,type Hooks} from "./lib.ts";

const A0=`pub struct S{pub x:u32}
pub struct Pt{pub x:u32,y:u32}
impl Pt{pub fn new(x:u32)->Pt{Pt{x,y:1}} pub fn sum(&self)->u32{self.x+self.y}}
pub trait Tr{fn t(&self)->u32;}
impl Tr for Pt{fn t(&self)->u32{ self.sum()*2 }}
fn private_helper(x:u32)->u32{ x+1 }
pub fn plain(x:u32)->u32{ private_helper(x)*2 }
pub fn plain2(x:u32)->u32{ x*3 }
#[inline] pub fn inl(x:u32)->u32{ x+10 }
pub fn generic<T:Into<u64>>(t:T)->u64{ t.into()+100 }
pub const fn cf(x:u32)->u32{ x+1000 }
pub fn small(x:u32)->u32{ x+1 }
pub fn make()->S{ S{x:5} }
pub fn tail()->u32{ 7 }
pub fn marker()->&'static str{ "a0" }
const M:usize=3;
pub fn arr<const N:usize>()->usize{ N }
pub fn plain_c(x:u32)->u32{ let f=|v:u32|v+1; f(x) }
pub fn uses_vec()->u32{ let mut v:Vec<S>=Vec::new(); v.push(S{x:1}); v.len() as u32 }
`;
const B=`const K:u32=a::cf(1);
pub fn run()->u32{ K+a::plain(1)+a::plain2(1)+a::inl(1)+a::generic(1u8) as u32+a::cf(1)+a::small(1)+a::tail()+a::make().x+a::Pt::new(2).sum()+a::Tr::t(&a::Pt::new(3))+bvec()+a::arr::<2>() as u32+a::plain_c(4) }
fn bvec()->u32{ let mut v:Vec<a::S>=Vec::new(); v.push(a::S{x:2}); v.len() as u32+a::uses_vec() }
#[inline] pub fn b_inl()->u32{ a::inl(5)+a::tail() }
pub fn gen_in_b<T:Into<u32>>(t:T)->u32{ a::plain(t.into()) }
pub fn mk()->a::Pt{ a::Pt::new(9) }
`;
const C=`pub fn run()->u32{ b::run()+a::tail()+pts() }
fn pts()->u32{ let mut v:Vec<a::Pt>=Vec::new(); v.push(b::mk()); v.push(a::Pt::new(4)); v.iter().map(|p|p.sum()).sum::<u32>()+std::mem::size_of::<a::Pt>() as u32 }
`;
const D=`pub fn run()->u32{ c::run()+b::b_inl()+a::plain(2) }
pub fn all()->String{ format!("{}:{}:{}", run(), b::gen_in_b(3u8), a::marker()) }
`;
const MAIN=`fn main(){ println!("{}", d::all()); println!("{}", b::b_inl()+b::gen_in_b(4u8)); }
`;
const once=(text:string,from:string,to:string)=>{const at=text.indexOf(from);if(at<0||text.indexOf(from,at+1)>=0)return undefined;return text.replace(from,()=>to);};
const edit=(from:string,to:string)=>(files:Record<string,string>)=>{const a=once(files.a!,from,to);return a===undefined?undefined:{...files,a};};
const VARIANTS:Variant[]=[
 {id:"a1",kind:"a private fn body, same length",edit:edit("fn private_helper(x:u32)->u32{ x+1 }","fn private_helper(x:u32)->u32{ x+2 }"),note:""},
 {id:"a2",kind:"a private fn body, adds lines (spans shift), behaviour equal",edit:edit("fn private_helper(x:u32)->u32{ x+1 }","fn private_helper(x:u32)->u32{\n let y=x+1;\n let z=y;\n z\n}"),note:""},
 {id:"a3",kind:"a private fn body gains a closure before later items (DefIndex shift), behaviour equal",edit:edit("fn private_helper(x:u32)->u32{ x+1 }","fn private_helper(x:u32)->u32{ let f=|v:u32|v+1; f(x) }"),note:""},
 {id:"a4",kind:"a pub fn body loses its Vec<S>::push instance (shared generic law)",edit:edit("pub fn uses_vec()->u32{ let mut v:Vec<S>=Vec::new(); v.push(S{x:1}); v.len() as u32 }","pub fn uses_vec()->u32{ 0 }"),note:""},
 {id:"a5",kind:"a private body gains an array repeat [0u8;4] (anonymous constant)",edit:edit("fn private_helper(x:u32)->u32{ x+1 }","fn private_helper(x:u32)->u32{ let t=[0u8;4]; x+1+t[0] as u32 }"),note:""},
 {id:"a6",kind:"a private body gains a nested fn item",edit:edit("fn private_helper(x:u32)->u32{ x+1 }","fn private_helper(x:u32)->u32{ fn inner(v:u32)->u32{ v+1 } inner(x) }"),note:""},
 {id:"a7",kind:"a private body gains an inline const",edit:edit("fn private_helper(x:u32)->u32{ x+1 }","fn private_helper(x:u32)->u32{ x+1+const{ 0 } }"),note:""},
 {id:"a8",kind:"a private body gains a literal constant generic argument arr::<3>()",edit:edit("fn private_helper(x:u32)->u32{ x+1 }","fn private_helper(x:u32)->u32{ x+1+arr::<3>() as u32*0 }"),note:""},
 {id:"a9",kind:"a private body gains a path constant generic argument arr::<M>()",edit:edit("fn private_helper(x:u32)->u32{ x+1 }","fn private_helper(x:u32)->u32{ x+1+arr::<M>() as u32*0 }"),note:""},
 {id:"a10",kind:"a private body with match, for, if, format!, unsafe (no definition tokens)",edit:edit("fn private_helper(x:u32)->u32{ x+1 }","fn private_helper(x:u32)->u32{ let mut s=0; for i in 0..3 { if i==1 { continue; } s+=i; } let o=Some(x); let v=unsafe{ o.unwrap_unchecked() }; match v { 0=>1, _=>v+1 } + s*0 + format!(\"{}\",x).len() as u32*0 }"),note:""},
 {id:"a11",kind:"a body edit inside a closure that exists before and after",edit:edit("pub fn plain_c(x:u32)->u32{ let f=|v:u32|v+1; f(x) }","pub fn plain_c(x:u32)->u32{ let f=|v:u32|v+2; f(x) }"),note:""},
 {id:"b1",kind:"b pub non-generic non-inline fn body, same length",edit:edit("pub fn plain2(x:u32)->u32{ x*3 }","pub fn plain2(x:u32)->u32{ x*4 }"),note:""},
 {id:"b2",kind:"b pub non-generic non-inline fn body, longer",edit:edit("pub fn plain2(x:u32)->u32{ x*3 }","pub fn plain2(x:u32)->u32{ let r=x*3; r+1 }"),note:""},
 {id:"b3",kind:"b trait impl method body (concrete type)",edit:edit("fn t(&self)->u32{ self.sum()*2 }","fn t(&self)->u32{ self.sum()*3 }"),note:""},
 {id:"b4",kind:"b small pub non-inline leaf fn body (cross-crate-inlinable at opt>0)",edit:edit("pub fn small(x:u32)->u32{ x+1 }","pub fn small(x:u32)->u32{ x+2 }"),note:""},
 {id:"c1",kind:"c #[inline] fn body",edit:edit("#[inline] pub fn inl(x:u32)->u32{ x+10 }","#[inline] pub fn inl(x:u32)->u32{ x+11 }"),note:""},
 {id:"c2",kind:"c generic fn body",edit:edit("t.into()+100","t.into()+101"),note:""},
 {id:"c3",kind:"c const fn body",edit:edit("pub const fn cf(x:u32)->u32{ x+1000 }","pub const fn cf(x:u32)->u32{ x+1001 }"),note:""},
 {id:"d1",kind:"d signature change, dependants do not compile",edit:edit("pub fn tail()->u32{ 7 }","pub fn tail()->u64{ 7 }"),note:""},
 {id:"d2",kind:"d layout change of a struct (private field added), dependants compile",edit:(files)=>{const a=once(files.a!,"pub struct Pt{pub x:u32,y:u32}","pub struct Pt{pub x:u32,y:u32,z:u64}");const b=a&&once(a,"Pt{x,y:1}","Pt{x,y:1,z:0}");return b===undefined?undefined:{...files,a:b};},note:""},
 {id:"d3",kind:"d pub fn gains a defaulted-compatible generic bound relaxation (signature, compatible)",edit:edit("pub fn marker()->&'static str{ \"a0\" }","pub fn marker()->&'static str{ \"a0\" }\npub fn marker2()->&'static str{ \"m\" }"),note:""},
 {id:"e1",kind:"e private item added at the end",edit:(files)=>({...files,a:files.a!+"fn unused_private()->u32{ 1 }\n"}),note:""},
 {id:"e2",kind:"e private item added in the middle (DefIndex shift)",edit:edit("pub fn plain(x:u32)->u32{","fn unused_private()->u32{ 1 }\npub fn plain(x:u32)->u32{"),note:""},
];
const LOW="a";
const mask=async():Promise<Hooks|undefined>=>{
 const key=(texts:Record<string,string>)=>texts[LOW]!;
 const live=await import(join(findRoot(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔭️interface/🟦️.ts")),staged=await import("./iface/🟦️.ts");
 const digest=(module:typeof staged)=>(texts:Record<string,string>)=>module.interfaceDigestV1([{name:"lib.rs",bytes:Buffer.from(key(texts))}]).digest as string;
 return{masks:{live:digest(live as never),staged:digest(staged)},archive:bytes=>({digest:staged.exportsDigestV1(bytes),names:staged.archiveSymbolsV1(bytes)})};
};

export async function main(profileId:string):Promise<string>{
 const profile=PROFILES[profileId]!,src=realpathSync(mkdtempSync(join(tmpdir(),"h171-src-")));
 mkdirSync(src,{recursive:true});
 const path=(name:string)=>join(src,name+".rs");
 const crates:Crate[]=[{name:"a",source:path("a"),externs:[],low:true},{name:"b",source:path("b"),externs:["a"]},{name:"c",source:path("c"),externs:["a","b"]},{name:"d",source:path("d"),externs:["a","b","c"]}];
 const writeSources=(texts:Record<string,string>)=>{for(const crate of crates)writeFileSync(crate.source,texts[crate.name]!);writeFileSync(path("main"),MAIN);};
 const base={a:A0,b:B,c:C,d:D};
 const masked=await mask();
 const flagsOf=(crate:Crate)=>crate.low?profile.libA:profile.lib;
 console.log("TOOLCHAIN "+toolchainVersion()+" PROFILE "+profile.id+" "+profile.note);
 const rows:Row[]=[];
 for(const variant of [undefined,...VARIANTS]){
  const row=measure(profile,crates,path("main"),base,variant,writeSources,flagsOf,masked);
  rows.push(row);
 }
 cleanup();
 return toolchainVersion()+" PROFILE "+profile.id+"\n"+rows.map(row=>"TRUTH "+compact(row)).join("\n");
}
