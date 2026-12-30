const {spawnSync}=require("node:child_process");
const {readFileSync}=require("node:fs");
const path=require("node:path");
const candidate=readFileSync(path.join(__dirname,"text-window-candidate.rs"),"utf8");
const run=(args,input)=>{const p=spawnSync("rustup",["run","nightly-2026-07-20","rustc",...args,"-"],{input,encoding:"utf8",maxBuffer:8*1024*1024});if(p.error)throw p.error;if(p.status!==0)throw Error(p.stderr);};
run(["--edition=2021","-Zparse-crate-root-only=yes","-Zunpretty=normal"],candidate);
const stubs=String.raw`
extern crate self as serde_json;
#[macro_export] macro_rules! json { ($($v:tt)*) => { String::from("fixture") }; }
mod semio_plugin {
    use std::marker::PhantomData;
    pub type UiAssemblyResult<T> = Result<T,PluginAssemblyError>;
    #[derive(Debug)] pub struct PluginAssemblyError;
    impl PluginAssemblyError { pub fn new(_: &'static str, _: &'static str) -> Self { Self } }
    pub struct TreeWindows<'a>(PhantomData<&'a ()>);
    impl TreeWindows<'_> { pub fn try_debit_row_chrome(&self,_:&str,_:usize)->bool {true} }
    pub struct UiText;
    impl UiText { pub fn try_from_str(_: &str)->Option<Self>{Some(Self)} pub fn clipped(_: &str)->Self{Self} }
    pub enum UiValue { Text(UiText), Map(()) }
    pub struct UiMapBuilder;
    impl UiMapBuilder { pub fn try_new()->Option<Self>{Some(Self)} pub fn try_insert(&mut self,_:String,_:UiValue)->Result<(),()>{Ok(())} pub fn finish(self){} }
    pub struct ActionId;
    impl ActionId { pub fn try_v1(_:&str,_:&str)->Option<Self>{Some(Self)} }
    pub const INTERACTION_SELECT_ACTION_ID:&str="select"; pub const INTERACTION_HOVER_ACTION_ID:&str="hover";
    pub struct BuiltNode;
    pub struct Builder;
    pub trait HasBase:Sized { fn try_id(self,_:impl AsRef<str>)->Result<Self,()> {Ok(self)} fn highlighted(self,_:bool)->Self{self} fn try_on_with(self,_:plugin_app_close_prelude::Trigger,_:ActionId,_:UiValue)->Result<Self,()>{Ok(self)} }
    impl HasBase for Builder {}
    pub trait HasChildren:Sized { fn try_child(self,_:BuiltNode)->Result<Self,()>{Ok(self)} }
    impl HasChildren for Builder {}
    pub trait Buildable { fn try_build(self)->Result<BuiltNode,()>; }
    impl Buildable for Builder { fn try_build(self)->Result<BuiltNode,()>{Ok(BuiltNode)} }
    impl Builder { pub fn target(self,_:())->Self{self} pub fn live(self,_:plugin_app_close_prelude::Liveness)->Self{self} }
    pub fn activation_target(_:(ActionId,Option<UiValue>))->UiAssemblyResult<()>{Ok(())}
    pub fn tree_window_indexed_section<F>(_:&TreeWindows<'_>,_:&str,_:plugin_app_close_prelude::Label,_:bool,_:usize,_:F)->UiAssemblyResult<BuiltNode> where F:FnMut(usize)->UiAssemblyResult<BuiltNode> {Ok(BuiltNode)}
    pub mod plugin_app_close_prelude {
        use super::{Builder,UiText};
        pub struct Label(pub UiText);
        pub enum Liveness { Polite } pub enum Trigger { HoverPreview }
        pub fn column()->Builder{Builder}
        pub fn text(_:Label)->Builder{Builder}
    }
}
mod semio_ui_contract {
    pub use crate::semio_plugin::BuiltNode;
    pub fn tree_item(_:crate::semio_plugin::plugin_app_close_prelude::Label)->crate::semio_plugin::Builder{crate::semio_plugin::Builder}
    pub fn tree()->crate::semio_plugin::Builder{crate::semio_plugin::Builder}
}
`;
const body=candidate.replace(/^\/\/!.*\n/,"");
const tests=String.raw`
#[test] fn anchors_use_full_revision_page_and_generation() {
 let a=TextAnchor{revision:[0;32],page:0,layer_generation:0};
 let mut b=TextAnchor{revision:[0;32],page:0,layer_generation:0};
 b.revision[31]=1; assert_ne!(section_key(&a),section_key(&b));
 b.revision=[0;32];b.page=1;assert_ne!(section_key(&a),section_key(&b));
 b.page=0;b.layer_generation=1;assert_ne!(section_key(&a),section_key(&b));
}
`;
run(["--crate-name","text_window_fixture","--edition=2021","--test","-Zno-codegen"],stubs+body+tests);
console.log("Pinned parser and no-codegen type check passed with explicit mock contracts; tests were compiled, not executed.");
