import { resolve } from "node:path";
import { text } from "./ifc-logical-fixture.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { parseIfc4x3Step }=await import(root+"/🚪️io/step.ts");
const { IfcEditHistory }=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts");
const { planIfc4x3SourceHistory }=await import(root+"/🧪️prototype/source-edits.ts");
const count=20000;
const tail=Array.from({length:count},(_,i)=>"#"+(1000+i)+"=IFCCARTESIANPOINT((1.E-05,"+i+".,0.));").join("\n");
const source=text.replace(/ENDSEC;\s*END-ISO-10303-21;/,tail+"\nENDSEC;\nEND-ISO-10303-21;");
const history=await IfcEditHistory.create(await parseIfc4x3Step(source));
await history.executeAsync({mutation:"setEntityValue",id:17n,index:2,path:[],
  value:{kind:"typedValue",value:{name:"IFCLOGICAL",items:[{kind:"enum",value:"T"}]}}},history.revision);
const timings=[];
for(let i=0;i<5;i++){
  const start=performance.now();
  if(!await planIfc4x3SourceHistory(history,{}))throw Error("Scalar plan refused");
  timings.push(performance.now()-start);
}
console.log(JSON.stringify({sourceBytes:Buffer.byteLength(source),extraRecords:count,samplesMs:timings,medianMs:[...timings].sort((a,b)=>a-b)[2]}));
