"""🧪️ Fixtures for the mentions of rust-names-2.py: the two real breaks, near misses, and for every rule a mutant of the parser that gets its case wrong without it.
Usage: python3 -I rust-names-2-test.py"""
import os,sys,types
C=os.path.dirname(os.path.abspath(__file__));SOURCE=open(C+"/rust-names-2.py",encoding="utf8").read()

def load(changes=()):
    """🧫️ The parser as a module, with anchors replaced to take a rule away."""
    s=SOURCE
    for old,new in changes:
        assert s.count(old)==1,("anchor",s.count(old),old);s=s.replace(old,new)
    m=types.ModuleType("rn2");m.__file__=C+"/rust-names-2.py";exec(compile(s,"rn2","exec"),m.__dict__);return m

REAL=load()
MANIFEST='[package]\nname="{}"\n[dependencies]\n{}'
BASE={
 "pack_core/Cargo.toml":MANIFEST.format("pack_core",""),
 "pack_core/src/lib.rs":"pub mod text;\npub use text::{Text, Node};",
 "pack_core/src/text.rs":"#[derive(Clone, Copy)]\npub enum Text<'a> { Contiguous(&'a str), Octets(u8) }\npub enum Node<'a> { Text(Text<'a>) }\nimpl Text<'_> { pub fn len(self) -> usize { 0 } }",
 "pack/Cargo.toml":MANIFEST.format("semio_pack",'pack_core={path="../pack_core"}\nserde_json="1"'),
 "pack/src/lib.rs":"pub use pack_core::{Text, Node};",
 "app/Cargo.toml":MANIFEST.format("app",'semio_pack={path="../pack"}\nserde_json="1"'),
 "app/src/lib.rs":"mod retained;\nmod shade;",
 "app/src/shade.rs":"pub const DARK: u8 = 0;",
 "app/io/data_uri.rs":"const PREFIX: &[u8] = b\"data:\";\npub struct UriStep;\npub struct EmbeddedBufferUri;",
}
HEAD='#[path = "../io/data_uri.rs"]\nmod input_uri;\n'

def findings(rs,retained,extra=()):
    """🔭️ ({(name, target)}, skip reasons) for the app fixture."""
    files={**BASE,"app/src/retained.rs":retained,**dict(extra)}
    rs.World.parsed.clear();w=rs.World(files,root="/nonexistent-fixture/")
    out=w.judge(w.crate("app/Cargo.toml","lib","app/src/lib.rs"))
    return {(k[1],k[2]) for k in out},set(w.skipped)

FIRST=HEAD+"""pub fn canonical_text() -> semio_pack::Text<'static> {
    semio_pack::Text::Contiguous(input_uri::PREFIX_TEXT)
}"""
SECOND="""use semio_pack::Node;
pub fn node() {
    use semio_pack::{Node as N, Text as Label};
    match 2u8 { 2 => Ok(N::Text(Label::PrefixedOctets { prefix: 0 })), _ => Err(()) };
}"""
FULL="pub fn t() { Ok(semio_pack::Text::PrefixedOctets { prefix: 0 }); }"
PREFIX=("PREFIX_TEXT","app/io/data_uri.rs");OCTETS=("PrefixedOctets","pack_core/src/text.rs")

def shade(body):
    """🌒️ A replaced shade module."""
    return {"app/src/shade.rs":body}

def kind(body):
    """🎨️ A shade module holding one enum, plus what follows it."""
    return shade("pub enum Kind { One, Two(u8) }\n"+body)

USE="use crate::shade::Kind;\n"
ASK=USE+"pub fn f(x: Kind) { match x { Kind::Gone => {} _ => {} } }"
GONE=("Gone","app/src/shade.rs")
FOUND=[
 ("break a: constant missing in a module mounted by a path",FIRST,{},{PREFIX}),
 ("break b: variant missing behind a renamed import inside a body",SECOND,{},{OCTETS}),
 ("break b: the same variant by its full path",FULL,{},{OCTETS}),
 ("variant missing in a match arm",ASK,kind(""),{GONE}),
 ("name missing in a type position","pub struct S { a: crate::shade::Gone }",{},{GONE}),
 ("middle name of a longer path missing","pub fn f() { let _ = crate::shade::Gone::deeper; }",{},{GONE}),
 ("called function missing in a module","pub fn f() { crate::shade::Gone(1); }",{},{GONE}),
 ("mention in an impl header","pub struct S;\nimpl crate::shade::Gone for S {}",{},{GONE}),
]
QUIET=[
 ("glob import leading outside the workspace","pub fn f() { let _ = crate::shade::Gone; }",shade("pub use serde_json::*;"),"crate outside the repository"),
 ("textual macro call in the target module","pub fn f() { let _ = crate::shade::Gone; }",shade("make_things!();"),"item macro make_things!"),
 ("include! in the target module","pub fn f() { let _ = crate::shade::Gone; }",shade('include!(concat!(env!("OUT_DIR"), "/g.rs"));'),"include! of a computed path"),
 ("enum body made by a macro",ASK,shade("pub enum Kind { One, more!() }"),"enum body made by a macro"),
 ("textual macro call in the enum's module",ASK,kind("make_things!();"),"macro calls in the enum's module"),
 ("derive-made associated name",USE+"pub fn f() { let _ = Kind::builder; }",shade("#[derive(Builder)]\npub enum Kind { One }"),"associated name that a trait or a derive may make"),
 ("trait-made associated name",USE+"pub fn f() { let _ = Kind::into; }",kind(""),"associated name that a trait or a derive may make"),
 ("attribute macro rewriting the enum",ASK,shade("#[open_enum]\npub enum Kind { One }"),"attribute macro on the enum"),
 ("impl of the enum made by a macro",ASK,kind("impl Kind { consts!(); }"),"impl of the enum made by a macro"),
 ("CamelCase associated constant of an impl",ASK,kind("impl Kind { pub const Gone: u8 = 0; }"),None),
 ("generic parameter with the name of an import",USE+"pub fn f<Kind: Default>() { let _ = Kind::Gone; }",kind(""),"local item, variable or generic parameter of that name"),
 ("generic parameter of the surrounding impl",USE+"pub struct S<T>(T);\nimpl<Kind: Default> S<Kind> { pub fn f() { let _ = Kind::Gone; } }",kind(""),"local item, variable or generic parameter of that name"),
 ("local variable with the name of a module","use crate::shade;\npub fn f() { let shade = 1; let _ = shade::Gone; }",{},"local item, variable or generic parameter of that name"),
 ("enum declared inside the body",USE+"pub fn f() { enum Kind { Gone } let _ = Kind::Gone; }",kind(""),"local item, variable or generic parameter of that name"),
 ("glob import inside the body brings the name","use crate::shade;\npub fn f() { use serde_json::*; let _ = shade::Gone; }",{},"glob import inside a body that cannot be followed"),
 ("Self",HEAD+"pub enum E { A }\nimpl E { fn f() { let _ = Self::Gone; } }",{},"Self"),
 ("cfg feature on the item",USE+"#[cfg(feature = \"x\")]\npub fn f() { let _ = Kind::Gone; }",kind(""),"mention behind a cfg feature or target"),
 ("cfg feature on a statement",USE+"pub fn f() { #[cfg(feature = \"x\")] let _ = Kind::Gone; }",kind(""),"mention behind a cfg feature or target"),
 ("cfg feature over the whole file",'#![cfg(feature = "x")]\n'+ASK,kind(""),"mention behind a cfg feature or target"),
 ("module declared twice under cfg","pub fn f() { let _ = crate::shade::inner::Gone; }",{**shade('#[cfg(unix)]\n#[path="a.rs"] pub mod inner;\n#[cfg(windows)]\n#[path="b.rs"] pub mod inner;'),"app/src/a.rs":"","app/src/b.rs":"pub struct Gone;"},"imported or declared in two ways or behind a cfg"),
 ("import in two ways under cfg",'#[cfg(unix)]\nuse crate::shade as target;\n#[cfg(windows)]\nuse crate::retained as target;\npub fn f() { let _ = target::Gone; }',{},"imported or declared in two ways or behind a cfg"),
 ("macro arguments",USE+"pub fn f(x: Kind) { assert!(matches!(x, Kind::Gone)); }",kind(""),None),
 ("raw identifier","pub fn f() { let _ = crate::shade::r#type; }",shade("pub const r#type: u8 = 0;"),None),
 ("path through a struct","pub fn f() { let _ = crate::shade::S::Gone; }",shade("pub struct S;"),"path through a struct"),
 ("leading name unknown","pub fn f() { let _ = nowhere::Gone; }",{},"leading name does not resolve"),
]
NEEDED=[
 ("module members are checked",'return ("miss",name,at["file"],"module "+at["name"])',"return None",FIRST,{}),
 ("enum variants are checked",'return ("miss",name,items[0][1],"enum "+what)',"return None",FULL,{}),
 ("imports inside bodies are followed","else:uses[alias]=path","else:pass",SECOND,{}),
 ("globs that lead outside",'        if unknown:return unknown\n','',QUIET[0][1],QUIET[0][2]),
 ("macros that make items",'if m["opaque"]:return ("unknown",m["opaque"])','pass',QUIET[1][1],QUIET[1][2]),
 ("include!",'if m["opaque"]:return ("unknown",m["opaque"])','pass',QUIET[2][1],QUIET[2][2]),
 ("macro-made enum body",'if any(x[0]["unsure"] for x in items):','if False:',QUIET[3][1],QUIET[3][2]),
 ("macros beside the enum",'if owner["opaque"]:','if False:',QUIET[4][1],QUIET[4][2]),
 ("derive-made and trait-made names",'if not camel(name):','if False:',QUIET[5][1],QUIET[5][2]),
 ("attribute macro on the enum",'if any(x[0]["rewritten"] for x in items):','if False:',QUIET[7][1],QUIET[7][2]),
 ("macro-made impl",'if any(unsure for of,_,unsure in impls if of==what):','if False:',QUIET[8][1],QUIET[8][2]),
 ("associated items of impls",'if any(name in names for _,names,_ in impls):','if False:',QUIET[9][1],QUIET[9][2]),
 ("generic parameters","names=generic_names(span)|bound_names(span)","names=bound_names(span)",QUIET[10][1],QUIET[10][2]),
 ("generic parameters of impls",'if own:around=','if False:around=',QUIET[11][1],QUIET[11][2]),
 ("local variables","names=generic_names(span)|bound_names(span)","names=generic_names(span)",QUIET[12][1],QUIET[12][2]),
 ("items declared in a body",' and i+1<n and ident(s[i+1]):names.add(s[i+1])',' and False:pass',QUIET[13][1],QUIET[13][2]),
 ("globs inside bodies",'            for glob_path in globs:','            for glob_path in ():',QUIET[14][1],QUIET[14][2]),
 ("cfg on items and statements",'elif gate=="gated" or self.shut(m):','elif False:',QUIET[16][1],QUIET[16][2]),
 ("cfg on statements","if j<n and isinstance(s[j],G):gate=both(gate,cfg_of([s[j]]));i=j+1;continue","if j<n and isinstance(s[j],G):i=j+1;continue",QUIET[17][1],QUIET[17][2]),
 ("cfg over a whole file",'elif cfg_of([s[j]])=="gated":mod["shut"]=True','elif False:pass',QUIET[18][1],QUIET[18][2]),
 ("names declared twice",'return self.shakes[key]','return False',QUIET[20][1],QUIET[20][2]),
 ("macro arguments",'if j<n and isinstance(s[j],G):i=j+1;continue\n        if ident(t) and not(i','if False:pass\n        if ident(t) and not(i',QUIET[21][1],QUIET[21][2]),
]

bad=0
def check(ok,line):
    """✅️ Prints one result."""
    global bad
    bad+=not ok;print("ok  " if ok else "FAIL",line)

for title,text,extra,want in FOUND:
    got,_=findings(REAL,text,extra);check(got==want,f"found: {title}: {sorted(n for n,_ in got)}")
for title,text,extra,why in QUIET:
    got,skipped=findings(REAL,text,extra);check(not got and(why is None or why in skipped),f"quiet: {title}: {why or 'holds'}"+("" if not got else f" REPORTED {got}")+("" if why is None or why in skipped else f" skipped {skipped}"))
for title,old,new,text,extra in NEEDED:
    right=findings(REAL,text,extra)[0];wrong=findings(load([(old,new)]),text,extra)[0]
    check(right!=wrong,f"needed: {title}: with {sorted(n for n,_ in right)}, without {sorted(n for n,_ in wrong)}")
print(f"{len(FOUND)} found, {len(QUIET)} quiet, {len(NEEDED)} rules; {bad} failures");sys.exit(bool(bad))
