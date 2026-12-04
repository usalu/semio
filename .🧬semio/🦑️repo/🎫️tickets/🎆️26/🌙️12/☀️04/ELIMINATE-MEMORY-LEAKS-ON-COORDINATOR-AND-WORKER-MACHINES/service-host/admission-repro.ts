import {randomBytes} from "node:crypto";
import {mkdirSync,mkdtempSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
const L=process.argv[2]??"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas";
const {casUsageHintPathV1}=await import(`${L}/🧹️collector/🟦️.ts`);
const {createCasGuardV1,resetCasGuardsV1}=await import(`${L}/🚦️guard/🟦️.ts`);
const {createCasStoreV1}=await import(`${L}/🗃️store/🟦️.ts`);
const {CAS_POLICY_V1}=await import(`${L}/🧬️schema/🟦️.ts`);
const MIB=1024*1024;resetCasGuardsV1();
const base=mkdtempSync(join(tmpdir(),"rcache-admission-")),root=join(base,"cas"),policy={...CAS_POLICY_V1,capBytes:4*MIB,minimumCapBytes:1,minAgeMs:0,admissionBudgetMs:200,transientGraceMs:1000};
const guard=createCasGuardV1({root,policy,refuseOverCap:true,partition:()=>({partition:base,totalBytes:200000*MIB,freeBytes:180000*MIB,role:"worker"})}),host=createCasStoreV1({root,policy,guard});
const digests:string[]=[];for(let i=0;i<5;i++){const r=await host.put(randomBytes(MIB));digests.push(r.hash);console.log("put",i,"ok");}
const {existsSync:ex,readFileSync:rf}=await import("node:fs"),cz=()=>ex(join(root,"v1","census.json"))?JSON.parse(rf(join(root,"v1","census.json"),"utf8")).atMs:null;
console.log("before pin census",cz(),Date.now());
await host.pin("test-holder",digests,600000);
console.log("after pin census",cz(),Date.now());
mkdirSync(join(root,"v1"),{recursive:true});writeFileSync(casUsageHintPathV1(root),JSON.stringify({version:1,bytes:5*MIB,atMs:Date.now()}));
const started=Date.now();
try{console.log("admit",JSON.stringify(await guard.admit(MIB)),Date.now()-started,"ms");}catch(error){console.log("refused",(error as Error).name,Date.now()-started,"ms");}
const {readFileSync,readdirSync,existsSync}=await import("node:fs");
const {readCasCensusV1}=await import(`${L}/🧹️collector/🟦️.ts`).catch(()=>({}));
console.log("v1",readdirSync(join(root,"v1")));
const census=join(root,"v1","census.json");if(existsSync(census))console.log("census",readFileSync(census,"utf8").slice(0,900),"pinAt~",started);
