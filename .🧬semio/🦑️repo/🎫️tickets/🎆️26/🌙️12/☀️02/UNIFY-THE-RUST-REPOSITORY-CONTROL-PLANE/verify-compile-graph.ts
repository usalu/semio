import {planCompileUnitsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🧮️units/🟦️.ts";
import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
const host={cores:10,availableMegabytes:7017,pressure:"normal" as const,grantedJobs:8,grantedMegabytes:3587,reservedJobMegabytes:3280,unitMegabytes:256};
for(const file of process.argv.slice(2)){
 const content=readFileSync(file,"utf8");
 const units=file.endsWith("graph.log")?JSON.parse(content).units:content.split("\n").filter(line=>line.startsWith('{"reason":"compiler-artifact"')).map(line=>JSON.parse(line));
 const targets=units.map((unit:{pkg_id?:string;package_id?:string;target:{name:string;kind:string[]}})=>{
  const id=(unit.pkg_id??unit.package_id)!;
  const [packageName,version]=id.slice(id.lastIndexOf("#")+1).split("@");
  assert.ok(packageName&&version);
  const kind=unit.target.kind[0];
  return {packageName,name:unit.target.name,kind:kind==="lib"?"library":kind==="bin"?"binary":kind};
 });
 assert.ok(targets.length>350);
 assert.equal(planCompileUnitsV1(host).preferred,1);
 assert.equal(planCompileUnitsV1(host,{needed:null},targets).preferred,2);
 console.log(file.split("/").pop(),targets.length,"units, 1 → 2 compiler jobs");
}
