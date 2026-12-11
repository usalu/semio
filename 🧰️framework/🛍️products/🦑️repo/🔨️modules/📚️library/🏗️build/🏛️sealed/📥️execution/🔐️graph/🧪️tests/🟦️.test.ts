import{describe,test,expect}from"bun:test";
import{createHash}from"node:crypto";
import{mkdtempSync,rmSync,writeFileSync,mkdirSync,readFileSync}from"node:fs";
import{join}from"node:path";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import schema from"./cases.schema.json" with{type:"json"};
import cases from"./cases.json" with{type:"json"};
import{physicalGraphDigestV1,verifyGraphClosureV1}from"../🟦️.ts";
import{closureEntrySitesV1}from"../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts";
const hash=(value:string)=>createHash("sha256").update(value).digest("hex");
test("graph entry roots are captured as two literal sites",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),sites=closureEntrySitesV1("graph.ts",source);
 expect(sites.map(site=>site.specifier)).toEqual(["../../../🏡️resident/🚪️client/🛰️plan/🟨️.mjs","../../../🧭️invocation/🛰️plan/🟦️.ts"]);
});
describe("captured graph closure",()=>{
 test("neutral fixture is valid",()=>expect(new Ajv().validate(schema,cases)).toBe(true));
 for(const row of cases as readonly {name:string;workspace:Record<string,string>;captured:Record<string,string>;imports:Record<string,Record<string,string>>;accepted:boolean}[])test(row.name,async()=>{
  const files=Object.entries(row.captured).map(([path,value])=>({path,sha256:hash(value),imports:row.imports[path]??{}}));
  const db=new Database(":memory:");db.run("CREATE TABLE source(path TEXT PRIMARY KEY, digest TEXT)");for(const [path,value]of Object.entries(row.workspace))db.run("INSERT INTO source VALUES (?,?)",[path,hash(value)]);
  const oracle=Object.entries(row.captured).every(([path,value])=>db.query<{digest:string},[string]>("SELECT digest FROM source WHERE path=?").get(path)?.digest===hash(value))&&Object.values(row.imports).every(imports=>Object.values(imports).every(target=>Object.hasOwn(row.captured,target)));db.close();
  let started=false;try{await verifyGraphClosureV1(files,["graph.mjs"],async path=>row.workspace[path]===undefined?undefined:hash(row.workspace[path]!),()=>{});started=true;}catch{}
  expect(started).toBe(row.accepted);expect(oracle).toBe(row.accepted);
 });
});

test("held physical workspace refuses stale kernel before launch",async()=>{
 const base=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});const root=mkdtempSync(join(base,"graph-proof-"));
 try{writeFileSync(join(root,"graph.mjs"),"fixed");const files=[{path:"graph.mjs",sha256:hash("stale"),imports:{}}];let launched=false;
  await expect((async()=>{await verifyGraphClosureV1(files,["graph.mjs"],path=>physicalGraphDigestV1(root,path,1024),()=>{});launched=true;})()).rejects.toThrow("differs");expect(launched).toBe(false);
  files[0]!.sha256=hash("fixed");await verifyGraphClosureV1(files,["graph.mjs"],path=>physicalGraphDigestV1(root,path,1024),()=>{});
  expect(await physicalGraphDigestV1(root,"graph.mjs",2)).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("cancellation prevents launch",async()=>{let launched=false;await expect((async()=>{await verifyGraphClosureV1([{path:"graph.mjs",sha256:hash("fixed"),imports:{}}],["graph.mjs"],async()=>hash("fixed"),()=>{throw Error("cancelled");});launched=true;})()).rejects.toThrow("cancelled");expect(launched).toBe(false);});
