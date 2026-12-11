const fs=require("fs"),path=require("path"),cp=require("child_process");
const [sourcePath, fixturePath, nativePath, version] = process.argv.slice(2);
const historical=version==="--head";
const source=historical?cp.execFileSync("git",["show","HEAD:"+sourcePath],{encoding:"utf8",timeout:3500}):fs.readFileSync(sourcePath,"utf8");
const {assets}=JSON.parse(fs.readFileSync(fixturePath,"utf8"));
const from=source.indexOf("#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum RuntimeAsset");
const until=source.indexOf("/// 🚫️ Why",from);
if(from<0||until<0)throw Error("missing asset loader declarations");
const definitions=source.slice(from,until);
const owned=definitions.includes("pub struct OwnedRuntimeAssets");
const firstFive=assets.slice(0,5).map(a=>JSON.stringify(a.file));
const header=String.raw`
use std::{alloc::{GlobalAlloc, Layout, System}, fs, io, path::{Path,PathBuf}, sync::atomic::{AtomicIsize, Ordering}};
const FILE_BYTES: usize = 4153;
struct Count;
static LIVE: AtomicIsize = AtomicIsize::new(0);
unsafe impl GlobalAlloc for Count {
  unsafe fn alloc(&self, layout: Layout)->*mut u8 {
    let result=unsafe {System.alloc(layout)};
    if layout.size()==FILE_BYTES && !result.is_null() {LIVE.fetch_add(1,Ordering::SeqCst);}
    result
  }
  unsafe fn dealloc(&self,mem:*mut u8,layout:Layout) {
    if layout.size()==FILE_BYTES {LIVE.fetch_sub(1,Ordering::SeqCst);}
    unsafe{System.dealloc(mem,layout);}
  }
}
#[global_allocator] static ALLOC:Count=Count;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum FontRole {Math,Serif,SerifItalic,Mono,Emoji}
impl FontRole {
  const fn asset_file_name(self)-> &'static str {ASSET_FONT_NAMES[self as usize]}
}
#[derive(Clone,Copy,Debug)] pub struct FontSet<'a> {math:&'a[u8],serif:&'a[u8],serif_italic:&'a[u8],mono:&'a[u8],emoji:&'a[u8]}
impl<'a> FontSet<'a> {
  fn get(&self,role:FontRole)->&'a[u8] {[self.math,self.serif,self.serif_italic,self.mono,self.emoji][role as usize]}
  fn try_from_loader<E>(mut read:impl FnMut(FontRole)->Result<&'a[u8],E>)->Result<Self,E>{
    Ok(Self {math:read(FontRole::Math)?,serif:read(FontRole::Serif)?,serif_italic:read(FontRole::SerifItalic)?,mono:read(FontRole::Mono)?,emoji:read(FontRole::Emoji)?})
  }
}
#[derive(Debug)] enum RuntimeAssetsInstallError {AlreadyInstalled}
impl std::fmt::Display for RuntimeAssetsInstallError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str("already installed")}}
static INSTALLS:AtomicIsize=AtomicIsize::new(0);
fn parse_runtime_assets(_:&RuntimeAssets<'_>)->Result<(),RuntimeAssetsInstallError>{Ok(())}
fn install_runtime_asset_bytes(a:Vec<u8>,b:Vec<u8>,c:Vec<u8>,d:Vec<u8>,e:Vec<u8>,f:Vec<u8>,g:Vec<u8>)->Result<(),RuntimeAssetsInstallError>{
 for (index,vector) in [a,b,c,d,e,f,g].iter().enumerate(){assert_eq!(vector.len(),FILE_BYTES);assert!(vector.iter().all(|byte|*byte==index as u8));}
 INSTALLS.fetch_add(1,Ordering::SeqCst);Ok(())
}
`;
const names="const ASSET_FONT_NAMES:[&str;5] = ["+firstFive.join(",")+"];";
const boot=String.raw`
 if args[2]=="boot" {
   let selected=if staged {RuntimeAssetRoot::Staged(base.to_path_buf())} else {RuntimeAssetRoot::Repository(base.to_path_buf())};
   install_runtime_assets_from_root(&selected).unwrap();
   assert_eq!(INSTALLS.load(Ordering::SeqCst),1);
   assert_eq!(LIVE.load(Ordering::SeqCst)-before,0);
   println!("{} owned native boot installed seven ordered assets",args[1]);
   return;
 }
`;
const main=String.raw`
fn main(){
 let args:Vec<_>=std::env::args().skip(1).collect();
 let base=Path::new(&args[0]);
 let staged=args[1]=="staged";
 let failure=args[2]=="missing";
 let before=LIVE.load(Ordering::SeqCst);
 BOOT_CASE
 {
  let load=if staged {ACTIVE::from_staged_root(base)} else {ACTIVE::from_root(base)};
  match load {
    Ok(value) => {
      assert!(!failure);
      let view=VIEW;
      for (index,asset) in RuntimeAsset::ALL.iter().enumerate() {
        let bytes=view.get(*asset);
        assert_eq!(bytes.len(),FILE_BYTES);
        assert!(bytes.iter().all(|byte|*byte==index as u8));
      }
    },
    Err(error) => {
      assert!(failure);
      assert_eq!(error.kind(),io::ErrorKind::NotFound);
      assert!(error.to_string().contains(RuntimeAsset::IconPack.file_name()));
    },
  }
 }
 let retained=LIVE.load(Ordering::SeqCst)-before;
 println!("{} {} retained={} input buffers",args[1],args[2],retained);
 assert_eq!(retained,0);
}
`.replaceAll("ACTIVE::",owned?"OwnedRuntimeAssets::":"RuntimeAssets::").replace("VIEW",owned?"value.as_borrowed()":"value").replace("BOOT_CASE",owned?boot:"");
const generated=path.join(__dirname,"🗑️generated");
fs.mkdirSync(generated,{recursive:true});
const temp=fs.mkdtempSync(path.join(generated,"native-asset-"));
const job=path.join(temp,"probe.rs"), bin=path.join(temp,process.platform==="win32"?"probe.exe":"probe");
let failed=false;
try {
  let ownerCode="";
  if(owned){
    const native=fs.readFileSync(nativePath,"utf8");
    const find=name=>{
      const start=native.indexOf(name), opening=native.indexOf("{",start);
      if(start<0||opening<0)throw Error(name);
      let depth=0;
      for(let index=opening;index<native.length;index++){
        if(native[index]==="{")depth++;
        else if(native[index]==="}"&&--depth===0)return native.slice(start,index+1);
      }
      throw Error(name);
    };
    ownerCode=find("pub enum RuntimeAssetRoot")+"\n"+find("pub fn install_runtime_assets_from_root");
  }
  fs.writeFileSync(job,header+names+definitions+ownerCode+main);
  const compiled=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition","2024","-Awarnings",job,"-o",bin],{encoding:"utf8",timeout:45000});
  if(compiled.status!==0) throw Error(compiled.stderr||String(compiled.error));
  for (const [layout, mode] of [["repo","missing"],["staged","missing"],["repo","valid"],["staged","valid"],...(owned?[["repo","boot"],["staged","boot"]]:[])]) {
    const root=path.join(temp,layout,mode);
    const f=mode==="missing"?assets.slice(0,-1):assets;
    const channels=JSON.parse(fs.readFileSync(fixturePath,"utf8")).channels;
    for (const [index,entry] of f.entries()) {
      const owner=channels.find(channel=>channel.id===entry.channel);
      const file=path.join(root,layout==="repo"?owner.directory:owner.id,entry.file);
      if(file.length>256) throw Error("fixture path exceeded limit");
      fs.mkdirSync(path.dirname(file),{recursive:true});
      fs.writeFileSync(file,Buffer.alloc(4153,index));
    }
    const result=cp.spawnSync(bin,[root,layout,mode],{encoding:"utf8",timeout:10000});
    process.stdout.write(result.stdout??"");process.stderr.write(result.stderr??"");
    failed ||= result.status!==0;
  }
} finally {fs.rmSync(temp,{recursive:true,force:true});}
if(failed)process.exitCode=1;
