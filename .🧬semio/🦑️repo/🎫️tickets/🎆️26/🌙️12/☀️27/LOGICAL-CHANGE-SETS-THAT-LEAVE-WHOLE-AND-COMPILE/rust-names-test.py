"""🧪️ Neutral cases for rust-names.py on an in-memory repository. Usage: python3 -I rust-names-test.py"""
import importlib.util,os,unittest
spec=importlib.util.spec_from_file_location("rs",os.path.join(os.path.dirname(os.path.abspath(__file__)),"rust-names.py"));rs=importlib.util.module_from_spec(spec);spec.loader.exec_module(rs)
CARGO='[workspace]\nmembers=["a","b"]\n[workspace.dependencies]\nrenamed={path="b",package="the-b"}\n'
A='[package]\nname="a"\n[lib]\npath="src/root.rs"\n[dependencies]\nrenamed={workspace=true}\nplain-c={path="../c"}\nserde="1"\n'
B='[package]\nname="the-b"\n'
C='[package]\nname="plain-c"\n'
def judge(root,**files):
    """⚖️ Names reported for crate a with the given extra files."""
    base={"Cargo.toml":CARGO,"a/Cargo.toml":A,"b/Cargo.toml":B,"c/Cargo.toml":C,"b/src/lib.rs":"pub mod m { pub fn f(a:u8,b:u8){} pub struct S; impl S { pub fn new(x:u8)->Self{S} } pub enum E{One,Two(u8)} }\npub use m::*;\n#[macro_export]\nmacro_rules! made { () => {} }","c/src/lib.rs":"pub use renamed_nothing::Q;\npub const K:u8=0;","a/src/root.rs":root}
    base.update({k.replace("__","/")+".rs":v for k,v in files.items()})
    w=rs.World(base,"/nonexistent/");c=w.crate("a/Cargo.toml","lib","a/src/root.rs")
    return sorted(k[1] for k in w.judge(c)),w

class Names(unittest.TestCase):
    """🔬️ One case per rule."""
    def check(self,expected,root,**files):self.assertEqual(expected,judge(root,**files)[0])
    def test_renames_reexports_and_globs(self):
        self.check([],"use renamed::{f, S, E::One, made, m::{self, f as g}}; use plain_c::K;")
        self.check(["gone"],"use renamed::{f, gone};")
        self.check([],"use renamed::m::{self as n, f}; use n::S;")
        self.check(["gone"],"mod x { pub use renamed::*; } use x::{f, gone};")
        self.check(["gone"],"mod x { pub use renamed::m::S as T; } use x::T; use x::gone;")
    def test_variants(self):
        self.check(["Three"],"use renamed::E::{Two, Three};")
        self.check(["Three"],"mod x { pub use renamed::E::*; } use x::{One, Three};")
    def test_extern_crate_and_unknown(self):
        self.check(["gone"],"extern crate renamed as other; use other::gone;")
        self.check([],"use serde::Nothing; use std::fmt::Nothing2; use plain_c::Q; mod x { make!(); } use x::Nothing3; use renamed::{f};")
        self.check([],"mod x { #[derive(Magic)] pub struct Foo; } use x::FooPatch;")
    def test_nested_path_attributes(self):
        self.check([],'#[path="deep/one.rs"] mod one; use one::two::three::X; use one::two::Y;',a__src__deep__one='#[path="."] pub mod two { #[path="three.rs"] pub mod three; pub use three::X as Y; }',a__src__deep__three="pub struct X;")
        self.check([],'mod outer; use outer::inner::leaf::X;',a__src__outer="pub mod inner { pub mod leaf; }",a__src__outer__inner__leaf="pub struct X;")
        self.check([],'mod outer; use outer::inner::X;',a__src__outer='pub mod inner { #[path="f.rs"] mod f; pub use f::X; }',a__src__outer__inner__f="pub struct X;")
        self.check([],'#[path="p"] mod inner { pub mod leaf; } use inner::leaf::X;',a__src__p__leaf="pub struct X;")
        self.check(["X"],'mod one; use one::X;',a__src__one="pub struct Z;")
    def test_include(self):
        self.check(["gone"],'mod x { include!("part.rs"); } use x::{P, gone};',a__src__part="pub struct P;")
    def test_unmounted_file_is_never_judged(self):
        _,w=judge("mod used;",a__src__used="",a__src__stray="use renamed::gone;")
        self.assertEqual([],w.mounting("a/src/stray.rs"));self.assertEqual(1,len(w.mounting("a/src/used.rs")))
    def test_cfg(self):
        self.check([],'#[cfg(feature="z")] use renamed::gone;')
        out,w=judge("#[cfg(test)] mod t { use renamed::gone; }");self.assertEqual(["gone"],out)
    def test_arity(self):
        self.check(["S::new (2 arguments, takes 1)"],"use renamed::S; fn go(){ let _ = S::new(1,2); }")
        self.check(["renamed::f (1 arguments, takes 2)"],"fn go(){ renamed::f(1); }")
        self.check([],"use renamed::S; fn go(){ S::new(|a,b| a); S::new(&mut |a,b| a); S::new(async|a,b| a); renamed::f(a|b, &move |x,y| x); S::new(g::<u8,u8>()); S::new((1,2),); v![S::new()]; renamed::f(1 < 2, 3 > 1); renamed::f(x as Y<u8,u8>, 1); }")
        self.check([],"struct T; impl T { fn h(self,a:HashMap<u8,u8>){} } fn go(){ T::h(t,|x:u8,y| -> Vec<u8> { x }); }")

if __name__=="__main__":unittest.main()
