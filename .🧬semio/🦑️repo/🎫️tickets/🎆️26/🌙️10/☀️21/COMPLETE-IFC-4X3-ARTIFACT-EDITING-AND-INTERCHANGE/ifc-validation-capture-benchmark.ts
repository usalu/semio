import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),{parseIfc4x3Step}=await import(root+"/🚪️io/step.ts"),{captureIfcGraphSteps,runIfcEditAsync}=await import(root+"/🧬️schema/🔺️diff/🟦️.ts");
const snapshot=await parseIfc4x3Step(await Bun.file(root+"/🧪️fixtures/official-cert/Infra-Landscaping.ifc").text(),{batchSize:4096});
for(let i=0;i<4;i++){const counts:Record<string,number>={},options={yieldEvery:4096,onProgress:(p:{phase:string})=>{counts[p.phase]=(counts[p.phase]??0)+1}};const start=performance.now(),out=await runIfcEditAsync(captureIfcGraphSteps(snapshot,"validateBase",options),options);console.log(JSON.stringify({trial:i,ms:performance.now()-start,entities:out.entities.length,counts}));}
