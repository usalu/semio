import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import fixture from "./unit-local-cas.json" with {type:"json"};
import schema from "./unit-local-cas.schema.json" with {type:"json"};

test("local wrapper compiles, reuses local CAS, and rejects changed source",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const repo=process.cwd(),generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated"),base=mkdtempSync(join(generated,"lc-")),sealRoot=join(generated,".s"),cache=join(base,"cache"),cas=join(base,"cas"),pkg=join(base,"pkg"),out=join(base,"out"),rustc=Bun.which("rustc");
 expect(rustc).toBeTruthy();mkdirSync(pkg);mkdirSync(out);const previous=process.env.SEMIO_CAS_ROOT,previousRemote=process.env.SEMIO_UNIT_CACHE_REMOTE;process.env.SEMIO_CAS_ROOT=cas;process.env.SEMIO_UNIT_CACHE_REMOTE="off";
 const db=new Database(":memory:");let ownedSeal=false;let hits=0;const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(){hits++;return new Response("refused",{status:503});}});
 try{
  const launch=await import(resolve(repo,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts"));
  const scanner=spawnSync(process.execPath,[resolve(repo,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/unit-closure-scan.ts"),launch.UNIT_CACHE_LOCAL_SCRIPT_V1],{encoding:"utf8"});expect(scanner.status).toBe(0);const scan=JSON.parse(scanner.stdout.trim().split("\n")[0]!);expect(scan.missing).toEqual([]);expect(scan.remote).toEqual([]);expect(join(sealRoot,"sealed",".stage-"+"0".repeat(12)).length+1+scan.maxRelativeUtf16).toBeLessThanOrEqual(256);
  mkdirSync(sealRoot);ownedSeal=true;const wrapper=launch.unitCacheWrapperV1(sealRoot);expect(wrapper).toBeTruthy();expect(wrapper!.startsWith(sealRoot)).toBe(true);
  const {readLookupsV1}=await import(resolve(repo,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts"));
  const version=spawnSync(rustc!,["-vV"],{encoding:"utf8"});expect(version.status).toBe(0);
  const env={...process.env,SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"test",SEMIO_UNIT_CACHE_WORKSPACE_ROOT:pkg,SEMIO_UNIT_CACHE_REMOTE:"off",SEMIO_REMOTE_CACHE_ENDPOINT:`http://127.0.0.1:${server.port}`,SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_OFFLOAD:"never",SEMIO_UNIT_CACHE_INNER:JSON.stringify([rustc]),SEMIO_UNIT_CACHE_TOOLCHAIN:version.stdout,SEMIO_UNIT_CACHE_SLOTS:"0",CARGO_MANIFEST_DIR:pkg,CARGO_PKG_NAME:"local_fixture",CARGO_PKG_VERSION:"1.0.0",RUSTC_BOOTSTRAP:"1"};
  const args=["--crate-name","local_fixture","--edition=2021","lib.rs","--error-format=json","--json=artifacts","--crate-type","lib","--emit=dep-info,metadata,link","-C","embed-bitcode=no","-C","metadata=12345678","-C","extra-filename=-12345678","--out-dir",out,"--remap-path-prefix="+pkg+"=."];
  const digests:string[]=[];db.exec("create table observed(source integer, outcome text)");
  for(const row of fixture.cases){writeFileSync(join(pkg,"lib.rs"),`pub const VALUE:u32=${row.source};\n`);for(const file of ["liblocal_fixture-12345678.rlib","liblocal_fixture-12345678.rmeta","local_fixture-12345678.d"])rmSync(join(out,file),{force:true});const child=Bun.spawn([wrapper!,rustc!,...args],{cwd:pkg,env,stdout:"pipe",stderr:"pipe"});const [status,diagnostics]=await Promise.all([child.exited,new Response(child.stderr).text(),new Response(child.stdout).text()]);if(status!==0)throw Error(`compiler status ${status}: ${diagnostics.slice(-3000)}`);const result=readLookupsV1(cache).at(-1)?.outcome;expect(result).toBe(row.outcome);const bytes=readFileSync(join(out,"liblocal_fixture-12345678.rlib"));expect(bytes.length).toBeGreaterThan(0);digests.push(createHash("sha256").update(bytes).digest("hex"));db.run("insert into observed values (?,?)",[row.source,result]);}
  const actual=db.query("select outcome from observed order by rowid").values().map(row=>row[0]);const expected=db.query("select case when source=lag(source) over (order by rowid) then 'local-hit' else 'miss' end from observed order by rowid").values().map(row=>row[0]);expect(actual).toEqual(expected);expect(digests[1]).toBe(digests[0]);expect(digests[2]).not.toBe(digests[0]);expect(hits).toBe(0);
 }finally{server.stop(true);db.close();if(previous===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previous;if(previousRemote===undefined)delete process.env.SEMIO_UNIT_CACHE_REMOTE;else process.env.SEMIO_UNIT_CACHE_REMOTE=previousRemote;if(ownedSeal)rmSync(sealRoot,{recursive:true,force:true});rmSync(base,{recursive:true,force:true});}
},120000);
