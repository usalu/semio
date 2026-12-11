const fs=require('fs'),path=require('path'),cp=require('child_process');
const dir=__dirname,gen=path.join(dir,'🗑️generated');fs.mkdirSync(gen,{recursive:true});
const source=fs.readFileSync('🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🦀️.rs','utf8');
function block(name){let i=source.indexOf(name),b=source.indexOf('{',i),n=0;if(i<0)throw Error('missing '+name);for(let p=b;p<source.length;p++){if(source[p]==='{')n++;else if(source[p]==='}'&&--n===0)return source.slice(i,p+1)}throw Error('unclosed')}
const staticLine=source.match(/^static HOST_RUNTIME_ASSET_FONTS:.*$/m)?.[0]??'';
const head=String.raw`use std::alloc::{GlobalAlloc,Layout,System};use std::sync::{OnceLock,atomic::{AtomicIsize,Ordering}};
struct Count;static LIVE:AtomicIsize=AtomicIsize::new(0);unsafe impl GlobalAlloc for Count{unsafe fn alloc(&self,l:Layout)->*mut u8{let p=unsafe{System.alloc(l)};if l.size()==4096&&!p.is_null(){LIVE.fetch_add(1,Ordering::SeqCst);}p}unsafe fn dealloc(&self,p:*mut u8,l:Layout){if l.size()==4096{LIVE.fetch_sub(1,Ordering::SeqCst);}unsafe{System.dealloc(p,l)}}}#[global_allocator]static ALLOC:Count=Count;
#[derive(Debug)]enum RuntimeAssetsInstallError{Malformed,AlreadyInstalled}
#[derive(Clone,Copy)]struct FontSet<'a>{math:&'a[u8],serif:&'a[u8],serif_italic:&'a[u8],mono:&'a[u8],emoji:&'a[u8]}
struct RuntimeAssets<'a>{fonts:FontSet<'a>,label_font:&'a[u8],icon_pack:&'a[u8]}
struct CompilerFonts<'a>(&'a[u8]);struct IconPack;struct Installed{fonts:Option<CompilerFonts<'static>>,emoji_font:&'static[u8],label_font:&'static[u8],icon_pack:IconPack}
static INSTALLED:OnceLock<Installed>=OnceLock::new();
fn parse_runtime_assets<'a>(a:&RuntimeAssets<'a>)->Result<(CompilerFonts<'a>,IconPack),RuntimeAssetsInstallError>{if a.fonts.math[0]==0{return Err(RuntimeAssetsInstallError::Malformed)}Ok((CompilerFonts(a.fonts.math),IconPack))}
`;
const wrap=block('pub fn install_runtime_assets('),actual=block('pub fn install_runtime_asset_bytes(');
const fixture=JSON.parse(fs.readFileSync(path.join(dir,'canvas-asset-custody-cases.json'),'utf8'));
let body='';for(const c of fixture)body+=`{let preinstalled=${c.preinstalled};let valid=${c.valid};if preinstalled{let _=INSTALLED.set(Installed{fonts:None,emoji_font:&[],label_font:&[],icon_pack:IconPack});}let before=LIVE.load(Ordering::SeqCst);let mut a=std::array::from_fn::<_,7,_>(|_|vec![u8::from(valid);4096]);let [a0,a1,a2,a3,a4,a5,a6]=a;let result=install_runtime_asset_bytes(a0,a1,a2,a3,a4,a5,a6);assert!(result.is_err());let delta=LIVE.load(Ordering::SeqCst)-before;println!("${c.name}: retained={}",delta);assert_eq!(delta,${c.expected},"${c.name} retained rejected bytes");}`;
const file=path.join(gen,'canvas_asset_custody.rs'),bin=path.join(gen,process.platform==='win32'?'canvas_asset_custody.exe':'canvas_asset_custody');fs.writeFileSync(file,head+'\n'+staticLine+'\n'+wrap+'\n'+actual+'\nfn main(){'+body+'}');
let r=cp.spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition','2024','-Awarnings',file,'-o',bin],{encoding:'utf8',timeout:45000});if(r.status!==0){process.stderr.write(r.stderr||String(r.error));process.exit(1)}r=cp.spawnSync(bin,[],{encoding:'utf8',timeout:10000});process.stdout.write(r.stdout);process.stderr.write(r.stderr);if(r.status!==0)process.exit(1);
