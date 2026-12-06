import {readFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [owner,session]=process.argv.slice(2);
const {compileJsonSchemaSubset,validateJsonSchemaSubset}=await import(pathToFileURL(join(owner,"🟦️.ts")).href);
const schema=JSON.parse(readFileSync(join(session,"🧬️session.json"),"utf8")).definitions.accepted;
const valid={accepted:true,index:1,offset:8,ended:false,text:"abc",origin:"worker",checkpoint:{pending:[226,130],started:true}};
const rows=[valid,{...valid,checkpoint:{pending:[256],started:true}}].map(row=>JSON.stringify(row));
const prepared=compileJsonSchemaSubset(schema);
for(let round=0;round<6;round++){
 for(const mode of (round%2?["prepared","whole"]:["whole","prepared"])){
  const start=performance.now();let failures=0;
  for(let i=0;i<2000;i++){
   const row=JSON.parse(rows[i%2]);
   const errors=mode==="prepared"?prepared.validate(row):validateJsonSchemaSubset(schema,row);
   failures+=Number(errors.length>0);
  }
  if(failures!==1000)throw Error("unexpected validation result");
  console.log(JSON.stringify({round,mode,elapsed:performance.now()-start,count:2000}));
 }
}
