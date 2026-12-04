import {writeFileSync,readFileSync} from "node:fs";
const O=process.argv[2]!,out=process.argv[3]!;
const {renderBuildHelpV1,readBuildHelpRequestV1}=await import(O+"/📖️help/🟦️.ts");
const catalog=JSON.parse(readFileSync(O+"/🔣️catalog.json","utf8"));
const fixturePath=O+"/🧪️tests/🧫️fixtures/📖️help/🔣️.json";
const snap=JSON.parse(readFileSync(fixturePath,"utf8"));
const entry=(name:string)=>name==="root"?[]:name.split(" ");
for(const language of catalog.languages){
  const rows=["root",...catalog.operations.flatMap((row:any)=>[row.name,...(row.subcommands??[]).map((sub:any)=>row.name+" "+sub.name)])];
  const next:Record<string,string[]>={};
  for(const row of rows)next[row]=renderBuildHelpV1(catalog,readBuildHelpRequestV1(catalog,entry(row)),language).split("\n");
  snap.snapshots[language]=next;
}
const raw=readFileSync(fixturePath,"utf8");
console.log("reserialises identically:",JSON.stringify(JSON.parse(raw),null,2)+"\n"===raw||JSON.stringify(JSON.parse(raw),null,2)===raw);
writeFileSync(out,JSON.stringify(snap,null,2)+(raw.endsWith("\n")?"\n":""));
