import {appendFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";
const ticket=import.meta.dir,generated=join(ticket,"🗑️generated"),routes=join(generated,"routes"),root=process.cwd();
const build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const load=(p:string)=>import(pathToFileURL(join(root,p)).href);
const {snapshotAdvanceV1,snapshotBasePathsV1}=await load(build+"/📸️snapshot/⏩️advance/🟦️.ts");
const {storeGateV1}=await load("🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts");
const binary=JSON.parse(readFileSync(join(routes,"batch-graph-integrated.json"),"utf8")).path;
process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=binary;
const dir=mkdtempSync(join(generated,"jb-")),live=join(dir,"s"),base=join(dir,"b"),store=join(dir,"store");
const sum=(v:string)=>createHash("sha256").update(v).digest("hex");
try{
 mkdirSync(join(live,"🧰️framework/a"),{recursive:true});mkdirSync(store);await storeGateV1.settle(store);
 const names=Array.from({length:384},(_,i)=>"🧰️framework/a/p"+String(i).padStart(4,"0")+".ts");
 for(const name of names)writeFileSync(join(live,name),"initial\n");
 const options={store,base,heavyMembers:[],link:async()=>{},sleep:async()=>{}};
 const baseline=await snapshotAdvanceV1({root:live,base},options);
 const segment=join(store,"v1/origins/g1-test/segments/000000000001.jsonl");mkdirSync(dirname(segment),{recursive:true});
 const rows=[];
 for(let turn=0;turn<3;turn++){
  const hash=createHash("sha256"),clock=Date.now();const records=[];
  for(const [i,name] of names.entries()){
   const body="round "+turn+" leaf "+i+"\n";writeFileSync(join(live,name),body);const sha=sum(body);
   hash.update(name+"\0"+sha+"\n");records.push(JSON.stringify({version:1,hlc:clock+"-"+String(i).padStart(6,"0")+"-g1-test",operation:"put",path:name,sha256:sha,bytes:Buffer.byteLength(body),executable:false}));
  }
  appendFileSync(segment,records.join("\n")+"\n");const start=performance.now();const result=await snapshotAdvanceV1({root:live,base},options);
  const expected="sha256:"+hash.digest("hex");if(result.digest!==expected||!result.consistent)throw Error(JSON.stringify({result,expected,baseline}));
  rows.push({round:turn,ms:performance.now()-start,files:names.length,digest:expected});
 }
 const label=process.env.SEMIO_BURST_LABEL??"baseline";
 writeFileSync(join(routes,"journal-burst-"+label+".json"),JSON.stringify({binary,rows},null,2));console.log(JSON.stringify(rows));
}finally{rmSync(dir,{recursive:true,force:true});}
