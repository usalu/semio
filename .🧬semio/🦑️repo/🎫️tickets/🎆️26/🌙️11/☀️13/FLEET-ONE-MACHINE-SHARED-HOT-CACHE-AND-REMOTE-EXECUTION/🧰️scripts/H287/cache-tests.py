import sys, os
sys.path.insert(0, os.path.dirname(__file__))
import stage as S
SPS = "/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/"
ST = SPS + "H287/stage-3"
U = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/"
rel = U + "🧭️remap/🧪️tests/🟦️.ts"
S.add(ST, rel, derive_from=SPS + "H284/stage-2/tree/" + rel)
p = os.path.join(ST, "tree", rel)
s = open(p).read()
s = s.replace('import {appleLinkV1,canonicalOutDirectoryArgumentsV1,', 'import {appleLinkV1,canonicalCargoSourceArgumentsV1,canonicalOutDirectoryArgumentsV1,', 1)
s = s.replace('debugMapArgumentsV1,installNameArgumentsV1,', 'debugMapArgumentsV1,installNameArgumentsV1,lineTablesV1,', 1)
assert "canonicalCargoSourceArgumentsV1" in s.split("\n")[6] and "lineTablesV1" in s.split("\n")[6]
s += r'''
test("the cargo source folders are remapped once, last, for every compile with an absolute cargo home; the key sees them as roles and every machine keys them alike",()=>{
 const args=["--crate-type","rlib","--out-dir","out","src/lib.rs"];
 expect(canonicalCargoSourceArgumentsV1(args,"/Users/a/.cargo")).toEqual([...args,"--remap-path-prefix=/Users/a/.cargo/registry/src=/cargo/registry/src","--remap-path-prefix=/Users/a/.cargo/git/checkouts=/cargo/git/checkouts"]);
 expect(canonicalCargoSourceArgumentsV1(args,"/Users/a/.cargo/")).toEqual(canonicalCargoSourceArgumentsV1(args,"/Users/a/.cargo"));
 const keyed=(home:string)=>canonicalCargoSourceArgumentsV1(args,home).map(machineNeutralRemapV1);
 expect(keyed("/Users/a/.cargo")).toEqual(keyed("/home/other/deeper/cargo-home"));
 expect(keyed("/Users/a/.cargo").slice(-2)).toEqual(["--remap-path-prefix=⟨cargo-registry-src⟩=/cargo/registry/src","--remap-path-prefix=⟨cargo-git-checkouts⟩=/cargo/git/checkouts"]);
 const once=canonicalCargoSourceArgumentsV1(args,"/Users/a/.cargo");
 expect(canonicalCargoSourceArgumentsV1(once,"/Users/a/.cargo")).toBe(once);
 expect(canonicalCargoSourceArgumentsV1([...args,"--remap-path-prefix=/Users/a/.cargo/registry/src=/cargo/registry/src"],"/Users/a/.cargo").filter(argument=>argument.includes("registry/src")).length).toBe(1);
 expect(canonicalCargoSourceArgumentsV1(args,"C:\\Users\\a\\.cargo").slice(-2)).toEqual(["--remap-path-prefix=C:\\Users\\a\\.cargo\\registry\\src=/cargo/registry/src","--remap-path-prefix=C:\\Users\\a\\.cargo\\git\\checkouts=/cargo/git/checkouts"]);
 for(const home of[undefined,"","relative/.cargo"])expect(canonicalCargoSourceArgumentsV1(args,home)).toBe(args);
 const probe=["--print","cfg"];expect(canonicalCargoSourceArgumentsV1(probe,"/Users/a/.cargo")).toBe(probe);
});
test("the line tables of a macOS binary are kept only on request: the debug map is left out by default and stays when asked",()=>{
 const link=["--crate-type","bin","--crate-name","t"];
 expect(debugMapArgumentsV1(link,"darwin")).toEqual(["-Clink-arg=-Wl,-S"]);
 expect(debugMapArgumentsV1(link,"darwin",false)).toEqual(["-Clink-arg=-Wl,-S"]);
 expect(debugMapArgumentsV1(link,"darwin",true)).toEqual([]);
 expect(lineTablesV1({SEMIO_CARGO_LINE_TABLES:"1"})).toBe(true);
 for(const value of[undefined,"","0","true"])expect(lineTablesV1({SEMIO_CARGO_LINE_TABLES:value})).toBe(false);
});
test("a unit compiled from a registry source in two cargo homes at different depths has the same bytes and holds neither home once the cargo sources are remapped (oracle: rustc and the bytes themselves)",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"remap-cargo-")));
 try{
  const build=(name:string,canonical:boolean):Buffer=>{
   const root=join(base,name,"ws"),home=join(base,name,"deep","er",".cargo"),crate=join(home,"registry","src","index.crates.io-1949cf8c6b5b557f","dep-1.0.0","src");
   mkdirSync(root,{recursive:true});mkdirSync(crate,{recursive:true});mkdirSync(join(root,"out"),{recursive:true});
   writeFileSync(join(crate,"lib.rs"),"pub fn here()->&'static str{file!()}\npub fn p(x:Option<u8>)->u8{x.unwrap()}\n");
   const args=["--edition=2021","-Cdebuginfo=2","--out-dir","out","--crate-type","rlib","--crate-name","dep","-Cmetadata=d","-Cextra-filename=-d",join(crate,"lib.rs")];
   const withFlags=canonical?[...canonicalCargoSourceArgumentsV1(canonicalWorkspaceArgumentsV1(args,root),home)]:args,run=spawnSync("rustc",withFlags as string[],{encoding:"utf8",cwd:root,env:{...process.env,RUSTC_BOOTSTRAP:"1"}});expect(run.status,run.stderr).toBe(0);
   const bytes=readFileSync(join(root,"out","libdep-d.rlib"));
   if(canonical){expect(bytes.includes(Buffer.from(home)),"no cargo home is left").toBe(false);expect(bytes.includes(Buffer.from("/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dep-1.0.0/src/lib.rs"))).toBe(true);}
   return bytes;
  };
  expect(build("raw-a",false).equals(build("raw-b/x",false)),"control: the cargo home alone changes the unit").toBe(false);
  expect(build("one",true).equals(build("two/y/z",true)),"the same registry unit is the same bytes in two cargo homes").toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});
test("a crate that reads `CARGO_MANIFEST_DIR` at run time instead of baking it in has the same bytes in two checkouts and holds no path, where the baked form keeps it (oracle: rustc and the bytes themselves)",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"remap-runtime-")));
 try{
  const build=(name:string):Buffer=>{
   const root=join(base,name);mkdirSync(join(root,"crate"),{recursive:true});mkdirSync(join(root,"out"),{recursive:true});
   writeFileSync(join(root,"crate","m.rs"),"pub fn manifest()->Option<std::ffi::OsString>{std::env::var_os(\"CARGO_MANIFEST_DIR\")}\n");
   const args=["--edition=2021","-Cdebuginfo=2","--out-dir","out","--crate-type","rlib","--crate-name","m","-Cmetadata=m","-Cextra-filename=-m","crate/m.rs"],run=spawnSync("rustc",[...canonicalWorkspaceArgumentsV1(args,root)] as string[],{encoding:"utf8",cwd:root,env:{...process.env,RUSTC_BOOTSTRAP:"1",CARGO_MANIFEST_DIR:join(root,"crate")}});expect(run.status,run.stderr).toBe(0);
   const bytes=readFileSync(join(root,"out","libm-m.rlib"));expect(bytes.includes(Buffer.from(root)),"no path of the checkout is left").toBe(false);return bytes;
  };
  expect(build("one").equals(build("two/deeper/still"))).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});
test.skipIf(process.platform!=="darwin")("a macOS binary keeps its file and line in a backtrace only with the line tables asked for, and the portable binary holds no path (oracle: rustc, dsymutil and the backtrace itself)",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"remap-lines-")));
 try{
  const build=(name:string,lineTables:boolean):{binary:Buffer;trace:string}=>{
   const root=join(base,name);mkdirSync(join(root,"src"),{recursive:true});mkdirSync(join(root,"out"),{recursive:true});
   writeFileSync(join(root,"src","lines.rs"),"fn boom(n:u32)->u32{if n==0{println!(\"{}\",std::backtrace::Backtrace::force_capture());0}else{boom(n-1)+1}}\nfn main(){println!(\"{}\",boom(3));}\n");
   const args=["--edition=2021","-Cdebuginfo=2","-Csplit-debuginfo=packed","--out-dir","out","--crate-type","bin","--crate-name","lines","src/lines.rs"];
   const withFlags=[...args,...canonicalWorkspaceArgumentsV1(args,root).slice(args.length),...debugMapArgumentsV1(args,"darwin",lineTables),...objectRootArgumentsV1(args,join(root,"out"),"darwin")],run=spawnSync("rustc",withFlags as string[],{encoding:"utf8",cwd:root,env:{...process.env,RUSTC_BOOTSTRAP:"1"}});expect(run.status,run.stderr).toBe(0);
   const ran=spawnSync(join(root,"out","lines"),[],{encoding:"utf8",cwd:root,env:{...process.env,RUST_BACKTRACE:"1"}});expect(ran.status,ran.stderr).toBe(0);
   return{binary:readFileSync(join(root,"out","lines")),trace:ran.stdout};
  };
  const [portable,portableOther,lines]=[build("a",false),build("b/deeper",false),build("c",true)];
  expect(portable.binary.equals(portableOther.binary),"the portable binary is the same bytes in two checkouts").toBe(true);
  expect(portable.binary.includes(Buffer.from(base)),"no path of a checkout in the portable binary").toBe(false);
  expect(portable.trace.includes("lines.rs:"),"no line table in the portable binary").toBe(false);
  expect(lines.trace.includes("lines.rs:"),"the file and line of the crate code come from the dSYM").toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});
'''
open(p, "w").write(s)
