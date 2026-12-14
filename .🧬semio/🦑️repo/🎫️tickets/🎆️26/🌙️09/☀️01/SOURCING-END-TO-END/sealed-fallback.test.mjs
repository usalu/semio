import {test} from "node:test";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve,dirname} from "node:path";
import {fileURLToPath} from "node:url";
import {createRequire} from "node:module";
import {runStoredGenerationV1,storedGenerationsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🛟️fallback/🟨️.mjs";
const here=dirname(fileURLToPath(import.meta.url)),workspace=process.cwd(),generated=join(here,"🗑️generated"),base=join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🛟️fallback"),read=p=>JSON.parse(readFileSync(p,"utf8")),policy=read(join(base,"🔣️.json")),schema=read(join(base,"🧬️schema/🔣️.json")),fixture=read(join(here,"sealed-fallback-cases.json")),Ajv=createRequire(import.meta.url)("ajv"),ajv=new Ajv({strict:true});
const fixtureSchema={type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["id","language","store","exit","lines"],additionalProperties:false,properties:{id:{type:"string",pattern:"^[a-z-]+$"},language:{enum:["","en","de"]},store:{enum:["current","missing","corrupt"]},exit:{type:"integer"},lines:{type:"array",items:{enum:["linkFailed","none"]}}}}}}};
test("stored fallback authenticates loader and reports first startup or no store",async()=>{
 assert.equal(ajv.validate(schema,policy),true);assert.equal(ajv.validate(fixtureSchema,fixture),true);mkdirSync(generated,{recursive:true});
 for(const row of fixture.cases){const root=mkdtempSync(join(generated,"sealed-fallback-"));try{
  const key="fixture-door",folder=join(root,"store",createHash("sha256").update(key).digest("hex").slice(0,16)),digest="a".repeat(64),marker=join(root,"marker.json");
  if(row.store!=="missing"){
   mkdirSync(folder,{recursive:true});
   const code='import fs from "node:fs";const payload=JSON.parse(fs.readFileSync(3,"utf8"));fs.writeFileSync(process.env.TEST_FALLBACK_MARKER,JSON.stringify({args:process.argv.slice(2),root:process.env.SEMIO_SEALED_WORKSPACE_ROOT,payload}));fs.writeSync(4,"ready");process.exit(23);';
   const hash=createHash("sha256").update(code).digest("hex");
   writeFileSync(join(folder,hash+".loader.js"),row.store==="corrupt"?code+" ":code);writeFileSync(join(folder,digest+".json"),JSON.stringify({token:"fixture"}));writeFileSync(join(folder,"current.json"),JSON.stringify({digest,loader:hash}));
  }
  const generations=storedGenerationsV1(folder);assert.equal(generations.length,row.store==="current"?1:0);
  let notices="";const exit=await runStoredGenerationV1({root,argv:["status","--json"],environment:{...process.env,SEMIO_LANGUAGE:row.language,TEST_FALLBACK_MARKER:marker},error:new Error("fixture refusal"),doorEntry:key,cacheDirectory:"store",say:text=>{notices+=text;}});
  assert.equal(exit,row.exit,row.id);
  const languages=row.language?[row.language]:["en","de"];for(const lang of languages)for(const kind of row.lines){const expected=policy.texts[kind][lang].replace("{reason}","fixture refusal").replace("{digest}",digest.slice(0,12));assert.ok(notices.includes(expected),row.id+" "+lang);}
  if(row.store==="current")assert.deepEqual(read(marker),{args:[digest,"--semio-role=door","status","--json"],root:resolve(root),payload:{token:"fixture"}});
  else assert.throws(()=>readFileSync(marker),{code:"ENOENT"});
 }finally{rmSync(root,{recursive:true,force:true});}}
});
