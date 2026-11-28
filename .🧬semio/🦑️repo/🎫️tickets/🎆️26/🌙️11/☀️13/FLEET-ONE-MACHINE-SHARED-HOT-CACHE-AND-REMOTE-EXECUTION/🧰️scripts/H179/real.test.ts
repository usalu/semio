import {expect,test} from "bun:test";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {defaultGraphLawPortV1,graphLawEdgesV1,graphLawsV1,readGraphLawWorldV1,type GraphLawPortV1} from "./🟦️.ts";
let root=import.meta.dir;while(!existsSync(join(root,"📋️build-owners.json")))root=dirname(root);
const snapshot=JSON.parse(readFileSync(join(import.meta.dir,"snapshot.json"),"utf8")) as {files:string[];ignored:string[]},base=defaultGraphLawPortV1(root),ignored=new Set(snapshot.ignored);
const port:GraphLawPortV1={...base,list:()=>snapshot.files,ignored:probes=>probes.filter(probe=>ignored.has(probe))};
test("report",async()=>{
 const t0=performance.now(),{world,unreadable}=readGraphLawWorldV1(port),t1=performance.now(),edges=graphLawEdgesV1(world),t2=performance.now(),calls:string[]=[],report=await graphLawsV1(world,{executor:async step=>{calls.push(step.id);return step.declared;}}),t3=performance.now();
 const kinds:Record<string,number>={};for(const finding of report.findings)kinds[finding.code]=(kinds[finding.code]??0)+1;const rows=report.findings.filter(finding=>finding.code!=="preparation-result-undeclared").map(finding=>[finding.severity,finding.code,finding.subject,finding.other??"",finding.path??"",...(finding.cycle?finding.cycle.edges.map(edge=>`${edge.from}->${edge.to}[${edge.kind}] ${edge.declarations.map(item=>item.file+" "+item.key).join("; ")}`):[]),...finding.declarations.map(item=>item.file+" "+item.key)].join(" | "));const undeclared=report.findings.filter(finding=>finding.code==="preparation-result-undeclared").map(finding=>finding.subject.slice(-60));const unused=report.findings.map(finding=>[finding.severity,finding.code,finding.subject,finding.other??"",finding.path??"",...(finding.cycle?finding.cycle.edges.map(edge=>`${edge.from}->${edge.to}[${edge.kind}] ${edge.declarations.map(item=>item.file+" "+item.key).join("; ")}`):[]),...finding.declarations.map(item=>item.file+" "+item.key)].join(" | "));
 expect(JSON.stringify({projects:world.projects.length,recipes:world.recipes.length,unreadable,edges:edges.length,readMs:Math.round(t1-t0),edgeMs:Math.round(t2-t1),lawsMs:Math.round(t3-t2),ran:calls,kinds,undeclared,findings:rows},null,1)).toBe("REPORT");
});
