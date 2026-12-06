import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFile} from "node:fs/promises";
import {readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
const root=process.cwd(),owner="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance",manifest=resolve(root,owner,"📦️packages/🦀️rust/Cargo.toml"),entry=resolve(root,owner,"🦀️.rs");
test("actual instance app production source fits its authored Rust boundary",async()=>{
 const {readRustSourceClosureV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts")),toml=Bun.TOML.parse(readFileSync(manifest,"utf8")) as any,limit=toml.package.metadata.semio["rust-source-boundary"],rows=await readRustSourceClosureV1([entry],root,["target_arch=\"wasm32\"","target_os=\"wasi\""],async path=>{try{return await readFile(path)}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}},{manifestDirectory:dirname(manifest),generated:()=>{}}),db=new Database(":memory:");
 try{db.exec("create table inputs(path text primary key, bytes integer, lines integer)");for(const row of rows)db.query("insert into inputs values(?,?,?)").run(row.path,row.bytes,row.activeLines);const totals=db.query<{files:number;bytes:number;lines:number},[]>("select count(*) files,sum(bytes) bytes,sum(lines) lines from inputs").get()!;console.log(`instance source: ${totals.files} files, ${totals.bytes} bytes, ${limit.maxSourceBytes-totals.bytes} bytes remaining, ${totals.lines} active lines`);expect(totals.files).toBeLessThanOrEqual(limit.maxSourceFiles);expect(totals.bytes).toBeLessThanOrEqual(limit.maxSourceBytes);expect(totals.lines).toBeLessThanOrEqual(limit.maxActiveLines);}finally{db.close();}
},30000);

test("the edited Rust files parse with the registered compiler",async()=>{
 const {spawnSync}=await import("node:child_process"),{registeredToolExecutableV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts"));
 const located=spawnSync(registeredToolExecutableV1("rustup"),["which","rustc"],{encoding:"utf8"});expect(located.status).toBe(0);
 for(const source of ["📥️staging/🧬️composer-api/📖️root-read.rs","🔌️plugin-app-impl/🦀️.rs"]){const result=spawnSync(located.stdout.trim(),["--edition=2021","--crate-type=lib","-Zunpretty=ast-tree",resolve(root,owner,source)],{encoding:"utf8",maxBuffer:24*1024*1024});expect(result.status,result.stderr).toBe(0);}
});
