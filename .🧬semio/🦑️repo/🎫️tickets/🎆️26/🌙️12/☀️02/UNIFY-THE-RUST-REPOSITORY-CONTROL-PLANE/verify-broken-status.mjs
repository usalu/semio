import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {readFileSync,mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {spawnSync} from "node:child_process";
import assert from "node:assert/strict";
import Ajv from "ajv";
const [checkout,binary,scratch]=process.argv.slice(2);
const build=join(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const load=async file=>import(pathToFileURL(join(build,file)).href);
const {brokenSectionV1,brokenFormatV1}=await load("💥️broken/🟦️.ts");
const schema=JSON.parse(readFileSync(join(build,"💥️broken/🧬️schema/🔣️.json")));
const verify=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Board"});
const test=JSON.parse(readFileSync(join(build,"🚢️fleet-status/⌨️command/💥️broken/🧪️tests/🔣️.json")));
for(const b of test.boards)assert.ok(verify(b),JSON.stringify(verify.errors));
const expected=brokenSectionV1(test.boards,test.now);
assert.deepEqual(expected.rows.map(x=>x.status),test.statuses);
assert.deepEqual(expected.rows.map(x=>x.origin),test.origins);
assert.deepEqual(expected.origins.map(x=>x.ageSeconds),test.ages);
if(binary){
 const store=mkdtempSync(join(scratch,"broken-"));
 try{
  for(const [i,b] of test.boards.entries()){
    const origin=join(store,"v1/origins",b.origin);mkdirSync(origin,{recursive:true});
    writeFileSync(join(origin,"broken.json"),JSON.stringify({...b,atMs:Date.now()+60_000}));
  }
  const opts={cwd:checkout,encoding:"utf8",env:{...process.env,SEMIO_FLEET_STORE_ROOT:store,SEMIO_WORKSPACE_ROOT:checkout,SEMIO_LANGUAGE:"en"}};
  const run=args=>{const p=spawnSync(binary,["fleet","status","--section=broken",...args],opts);assert.equal(p.status,0,p.stderr);return p.stdout};
  const {runFleetCliV1}=await load("🚢️fleet-status/⌨️command/🟦️.ts");
  async function oracle(args,env=opts.env){
    const lines=[],diagnostics=[];
    const code=await runFleetCliV1(checkout,["status","--section=broken",...args],env,line=>lines.push(line),{refuse:line=>diagnostics.push(line)});
    return {code,text:lines.length?lines.join("\n")+"\n":"",diagnostics};
  }
  const result=JSON.parse(run(["--json"])).sections.broken;assert.deepEqual(result.rows,expected.rows);assert.deepEqual(result.counts,expected.counts);
  const ts=await oracle(["--json"]);assert.equal(ts.code,0);const other=JSON.parse(ts.text).sections.broken;assert.deepEqual(other.rows,result.rows);assert.deepEqual(other.counts,result.counts);
  for(const lang of ["en","de"])for(const limit of [1,2]){
    const args=["--lang="+lang,"--limit="+limit];
    const nativeText=run(args);
    assert.equal(nativeText,brokenFormatV1(result,lang,limit).join("\n")+"\n");
    assert.equal(nativeText,(await oracle(args)).text);
  }
  for(const child of ["empty","missing"]){
    const sub=join(store,child);if(child==="empty")mkdirSync(sub);
    const env={...opts.env,SEMIO_FLEET_STORE_ROOT:sub},args=["--json"];
    const n=spawnSync(binary,["fleet","status","--section=broken",...args],{...opts,env});
    const other=await oracle(args,env);
    assert.equal(n.status,other.code,n.stderr);assert.deepEqual(JSON.parse(n.stdout).sections,JSON.parse(other.text).sections);
    assert.equal(n.stderr.trim(),other.diagnostics.join("\n"));
  }
 }finally{rmSync(store,{recursive:true,force:true})}
}
console.log(binary?"Public Rust and Bun fleet sections matched for valid, empty and missing stores":"Closed board schema and freshest checks verified");
