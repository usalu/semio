/** 🛠️ Restores an exact R236 query preimage after a partial rollback. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";

const overlay=resolve(import.meta.dirname,"ifc2x3-positive-measure-inspector-overlay.ts");
const sha=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
const source=readFileSync(overlay,"utf8");
assert.equal(sha(source),"f81c3e1916730007e6dc5e3102ab11cdf4cd3cdd843887978f6f10ecf74bfe78");
const lines=source.split("\n");
const virtual=lines.slice(0,7).join("\n")+"\nexport function querySource(){\n let q=readFileSync(files.query,\"utf8\");\n"+lines.slice(10,26).join("\n")+"\nreturn q;\n}";
plugin({name:"r236-query-repair",setup(builder){
  builder.onLoad({filter:/ifc2x3-positive-measure-inspector-overlay[.]ts$/u},({path})=>
    path===overlay?{contents:virtual,loader:"ts"}:undefined);
}});
const {files,querySource}=await import(pathToFileURL(overlay).href);
const before="844cdb3ec84a3125de387aca024a386804e57ff6dab34723d4ed943916c67aa8";
const after="93981e7b2d0f112e226cef52e73ef5b258bd8a465b6eb0580fc70ce66545b11c";
const owner="4fc8ba839da9e06679a1efaf16549504f3b2efe75cb8ab125f5fdc505f8ad9b3";
const panel="7899d4f05910b6d36231990405242ea7a2f1b41783d11be1389262d44174689a";
function verify(){
  assert.ok(lstatSync(files.query).isFile());
  assert.equal(sha(readFileSync(files.query)),before);
  assert.equal(sha(readFileSync(files.owner)),owner);
  assert.equal(sha(readFileSync(files.panel)),panel);
}
verify();
const next=querySource();
assert.equal(sha(next),after);
const apply=process.argv.at(-1)==="--apply";
if(apply){
  const temp=resolve(import.meta.dirname,"🗑️generated","r236-query-"+process.pid+".ts");
  writeFileSync(temp,next,{flag:"wx",mode:lstatSync(files.query).mode});
  verify();
  renameSync(temp,files.query);
  assert.equal(sha(readFileSync(files.query)),after);
}
console.log(JSON.stringify({before,after,owner,panel,applied:apply}));