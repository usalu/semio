/** 🧪 Verifies that a partial or mixed-package browser run cannot stage an IFC release. */
import {expect,test} from "bun:test";
import {basename,relative,sep} from "node:path";
import {integratedEvidenceSlices,integratedPin,integratedPlan,parseIntegratedReleaseEvidence} from "./ifc-integrated-release-evidence.ts";

const registry="a".repeat(64);
const record={command:"repo capacity run /*ifc-integrated-sweep --run*/",state:"finished",exitCode:0};
const uniqueFiles=new Set(integratedEvidenceSlices.flatMap(row=>row.files)).size;
function receipt(){
 const outcomes=integratedEvidenceSlices.map(({files},index)=>({index,exit:0,cases:files.length,assertions:2*files.length}));
 const lines=integratedEvidenceSlices.flatMap(({files,candidate,engine},index)=>[
  "bun test v1.4.2",
  ...files.flatMap(path=>[relative(process.cwd(),path).split(sep).join("/") + ":","(pass) exercised [1.00ms]"]),
  " "+files.length+" pass"," 0 fail"," "+2*files.length+" expect() calls",
  "Ran "+files.length+" tests across "+files.length+" files.",
  JSON.stringify({slice:index+"/"+integratedEvidenceSlices.length,candidate,registry,manifestSha256:integratedPin,
   files:files.map(path=>basename(path)),engine,...outcomes[index]}),
 ]);
 lines.push(JSON.stringify({mode:"--run",registry,manifestSha256:integratedPin,plan:integratedPlan,uniqueFiles,outcomes}));
 return lines.join("\n");
}
test("every integrated slice contributes its per-file accounting",()=>{
 const files=integratedEvidenceSlices.reduce((sum,row)=>sum+row.files.length,0);
 expect(parseIntegratedReleaseEvidence(record,receipt(),registry)).toEqual({uniqueFiles,files,cases:files,assertions:2*files});
});
test("a missing record, skipped case, changed package or nonterminal owner is inadmissible",()=>{
 const full=receipt();
 for(const changed of [
   full.replace(/^\{"slice":"1\/29".*\n/mu,""),
   full.replace("(pass) exercised","(skip) exercised"),
   full.replace(integratedPin,"b".repeat(64)),
   full.replace('"mode":"--run"','"mode":"--slice"'),
   full+"\n"+full.split("\n").at(-1),
 ])expect(()=>parseIntegratedReleaseEvidence(record,changed,registry)).toThrow();
 expect(()=>parseIntegratedReleaseEvidence({...record,state:"running"},full,registry)).toThrow();
 expect(()=>parseIntegratedReleaseEvidence({...record,exitCode:1},full,registry)).toThrow();
});
