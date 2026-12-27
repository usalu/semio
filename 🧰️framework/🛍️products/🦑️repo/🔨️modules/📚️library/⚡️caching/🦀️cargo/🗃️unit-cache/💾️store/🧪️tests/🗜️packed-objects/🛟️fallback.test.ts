import {afterAll,expect,test} from "bun:test";
import {declarePackedReaderV1} from "../../../../../../🏗️build/🗄️cas/🗜️packed/🎓️reader/🧪️tests/🧰️declared.ts";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {casPackedPathV1,packCasBytesSyncV1} from "../../../../../../🏗️build/🗄️cas/🗜️packed/🟦️.ts";


declarePackedReaderV1(join(tmpdir(),"semio-declared-reader-"+process.pid));
/** 🛟️ Contract: whatever is wrong with the store, the compiler wrapper ends with status 0 and the outputs the compiler itself writes: it serves a unit with sound packed objects without compiling, and compiles when an object is damaged, when one is gone and when the store cannot be written.
 * @see ../../../📜️script.ts */
const base=realpathSync(mkdtempSync(join(tmpdir(),"packed-fallback-")));
afterAll(()=>{chmodSync(base,0o755);rmSync(base,{recursive:true,force:true});});
const wrapper=resolve(import.meta.dir,"../../../📜️script.ts"),toolchain=/channel\s*=\s*"([^"]+)"/u.exec(readFileSync(resolve(import.meta.dir,"../../../../../../../../../../../rust-toolchain.toml"),"utf8"))![1]!;
const sha=(path:string):string=>createHash("sha256").update(readFileSync(path)).digest("hex"),objects=(cas:string):string[]=>{const root=join(cas,"v1","o");return existsSync(root)?readdirSync(root,{recursive:true}).map(name=>join(root,String(name))).filter(path=>/[0-9a-f]{62}$/u.test(path)):[];};
function setting(label:string){
 const root=join(base,label),cas=join(root,"cas"),pkg=join(root,"pkg"),cache=join(root,"u"),count=join(root,"compiles");mkdirSync(join(pkg,"src"),{recursive:true});mkdirSync(cache);writeFileSync(count,"");
 writeFileSync(join(pkg,"src","lib.rs"),"pub fn answer()->u32{42}\npub static TEXT:&str=\""+"semio ".repeat(4000)+"\";\n");
 const inner=join(root,"rustc.sh");writeFileSync(inner,`#!/bin/sh\ncase "$*" in *"--crate-name fixture"*) echo x >> '${count}';; esac\nexec rustc "$@"\n`);chmodSync(inner,0o755);
 let lanes=0;
 const compile=()=>{
  const lane=join(cache,"l","t"+lanes++),out=join(lane,"out");mkdirSync(out,{recursive:true});
  const done=spawnSync(process.execPath,[wrapper,"rustc","--crate-name","fixture","--edition=2021",join(pkg,"src","lib.rs"),"--error-format=json","--json=diagnostic-rendered-ansi,artifacts","--crate-type","lib","--emit=dep-info,metadata,link","-C","metadata=0123456789abcdef","-C","extra-filename=-0123456789abcdef","--out-dir",out],{cwd:pkg,encoding:"utf8",timeout:30000,env:{PATH:process.env.PATH,HOME:process.env.HOME,TMPDIR:process.env.TMPDIR,RUSTUP_TOOLCHAIN:toolchain,CARGO_MANIFEST_DIR:pkg,CARGO_PKG_NAME:"fixture",CARGO_PKG_VERSION:"0.0.0",SEMIO_CAS_ROOT:cas,SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"t",SEMIO_UNIT_CACHE_LANE_ROOT:lane,SEMIO_UNIT_CACHE_INNER:JSON.stringify([inner]),SEMIO_UNIT_CACHE_REMOTE:"off",SEMIO_OFFLOAD:"never",SEMIO_UNIT_CACHE_SLOTS:"0",SEMIO_LANGUAGE:"en"}});
  return{status:done.status,stderr:done.stderr,library:join(out,"libfixture-0123456789abcdef.rlib")};
 };
 return{cas,compile,compiles:()=>readFileSync(count,"utf8").length/2,pack:()=>{for(const raw of objects(cas)){const packed=packCasBytesSyncV1(readFileSync(raw));if(packed===undefined)continue;writeFileSync(casPackedPathV1(raw),packed);chmodSync(raw,0o644);rmSync(raw);}},packed:()=>readdirSync(join(cas,"v1","o"),{recursive:true}).map(name=>join(cas,"v1","o",String(name))).filter(path=>path.endsWith(".z"))};
}

for(const row of [{name:"sound",compiles:1},{name:"damaged",compiles:2},{name:"gone",compiles:2}] as const)test(`a unit whose packed objects are ${row.name} takes ${row.compiles} compile(s) in two builds and gives the same library`,()=>{
 const at=setting(row.name),first=at.compile();expect(first.status,first.stderr).toBe(0);expect(at.compiles()).toBe(1);
 at.pack();expect(at.packed().length).toBeGreaterThan(0);
 for(const path of at.packed()){if(row.name==="gone")rmSync(path);if(row.name==="damaged"){const bytes=readFileSync(path);bytes[Math.floor(bytes.length/2)]!^=4;writeFileSync(path,bytes);}}
 const second=at.compile();expect(second.status,second.stderr).toBe(0);expect(at.compiles()).toBe(row.compiles);expect(sha(second.library)).toBe(sha(first.library));
 const third=at.compile();expect(third.status,third.stderr).toBe(0);expect(at.compiles(),"the store healed").toBe(row.compiles);expect(sha(third.library)).toBe(sha(first.library));
},90000);

test("a store that cannot be written never fails a compile",()=>{
 const at=setting("unwritable");writeFileSync(at.cas,"a file where the store belongs");
 for(const round of [1,2]){const done=at.compile();expect(done.status,done.stderr).toBe(0);expect(existsSync(done.library)).toBe(true);expect(at.compiles()).toBe(round);}
},60000);
