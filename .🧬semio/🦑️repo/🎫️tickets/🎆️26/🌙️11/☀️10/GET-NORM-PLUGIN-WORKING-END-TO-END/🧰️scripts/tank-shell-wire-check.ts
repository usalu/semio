import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";

const ticket = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END";
const root = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema";
function view(file: string): Map<string,string> {
  if (process.env.TANK_SHELL_LIVE === "1") {
    const result = new Map<string,string>();
    const patch = readFileSync(`${ticket}/${file}`, "utf8");
    for (const match of patch.matchAll(/^\+\+\+ b\/(.+)$/gm)) result.set(match[1], readFileSync(match[1], "utf8"));
    return result;
  }
  const lines = readFileSync(`${ticket}/${file}`, "utf8").match(/[^\n]*\n|[^\n]+$/g) ?? [];
  const views = new Map<string,string>();
  let i = 0;
  while (i < lines.length) {
    if (!lines[i].startsWith("--- ")) throw Error(`bad header at ${i}`);
    const source=lines[i].slice(4).trimEnd(), name=lines[i+1].slice(6).trimEnd(); i+=2;
    const original=source==="/dev/null" ? [] : readFileSync(name,"utf8").match(/[^\n]*\n|[^\n]+$/g) ?? [];
    const out:string[]=[]; let pos=0;
    while(i<lines.length && lines[i].startsWith("@@ ")) {
      const m=/^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/.exec(lines[i++]); if(!m) throw Error(`bad hunk ${name}`);
      const start=Number(m[1]) ? Number(m[1])-1 : 0;
      if(start<pos) throw Error(`overlap ${name}`); out.push(...original.slice(pos,start)); pos=start;
      let removed=0, added=0;
      while(i<lines.length && !lines[i].startsWith("@@ ") && !lines[i].startsWith("--- ")) {
        const op=lines[i][0]; let text=lines[i++].slice(1);
        if(i<lines.length && lines[i].startsWith("\\ No newline")) { text=text.replace(/\n$/,""); i++; }
        if(op===" " || op==="-") { if(original[pos]!==text) throw Error(`preimage ${name}:${pos+1}`); pos++; removed++; }
        if(op===" " || op==="+") { out.push(text); added++; }
        if(!" +-".includes(op)) throw Error(`bad op ${op}`);
      }
      if(removed!==Number(m[2]??1)||added!==Number(m[4]??1)) throw Error(`bad count ${name}`);
    }
    out.push(...original.slice(pos)); views.set(name,out.join(""));
  }
  return views;
}
const src=view("tank-shell-integration.patch"), fixtures=view("tank-shell-fixtures.patch");
const snapshot=JSON.parse(src.get(`${root}/📸️snapshot/🔣️.json`)!);
const artifact=JSON.parse(src.get(`${root}/🔣️.json`)!);
const diff=JSON.parse(src.get(`${root}/🔺️diff/🔣️.json`)!);
const ajv=new Ajv({strictSchema:true, strictTypes:false, allErrors:true});
ajv.addFormat("double", {type:"number", validate:Number.isFinite});
const keys=new Set<string>(); function collect(x:unknown) { if(x&&typeof x==="object") for(const [k,v] of Object.entries(x)) { if(k.startsWith("x-")) keys.add(k); collect(v); } }
collect(snapshot); collect(artifact); collect(diff); for(const keyword of keys) ajv.addKeyword({keyword});
ajv.addSchema(snapshot); ajv.addSchema(artifact); ajv.addSchema(diff);
const checkSnapshot=ajv.getSchema(snapshot.$id)!; const checkArtifact=ajv.getSchema(artifact.$id)!; const checkDiff=ajv.getSchema(diff.$id)!;
const transpiler=new Bun.Transpiler({loader:"ts", target:"bun"});
const registry=pathToFileURL(`${process.cwd()}/✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🟦️.ts`).href;
const asModule=(code:string)=>`data:text/javascript;base64,${Buffer.from(transpiler.transformSync(code)).toString("base64")}`;
const snapTS=src.get(`${root}/📸️snapshot/🟦️.ts`)!.replaceAll("@semio-tech/norm-js/registry/contract",registry);
const snapUrl=asModule(snapTS); const snapshotModule=await import(snapUrl);
const diffTS=src.get(`${root}/🔺️diff/🟦️.ts`)!.replaceAll("@semio-tech/norm-js/registry/contract",registry).replaceAll("../📸️snapshot/🟦️.ts",snapUrl);
const diffModule=await import(asModule(diffTS));
let count=0;
for(const [name,text] of fixtures) {
  const value=JSON.parse(text);
  if(!checkSnapshot(value)) throw Error(`snapshot ${name}: ${JSON.stringify(checkSnapshot.errors?.slice(0,3))}`);
  if(!checkArtifact(value)) throw Error(`artifact ${name}: ${JSON.stringify(checkArtifact.errors?.slice(0,3))}`);
  snapshotModule.parseEn1998Snapshot(value); count++;
}
const section={id:"base",bottomM:0,topM:10,source:"analysis",radiusM:5,thicknessM:.012,modulusPa:210e9,yieldPa:235e6,minPressurePa:0,maxPressurePa:50000,quality:"normal",elasticDemandPa:0,plasticDemandPa:0,elasticCoverageSource:"height"};
const assessment={id:"shell",tankId:"tk-1",scope:"cylindrical-steel",heightM:10,rosterSource:"drawing",sections:[section]};
const empty=()=>({removed:[],inserted:[],moved:[],modified:[]});
const changes=Object.fromEntries(diff.required.map((key:string)=>[key,empty()]));
changes.tankShellAssessments={...empty(),inserted:[{index:0,row:assessment}],modified:[{id:"shell",patch:{sections:[section],scope:"unconfirmed"}}]};
if(!checkDiff(changes)) throw Error(`diff ${JSON.stringify(checkDiff.errors)}`);
diffModule.parseEn1998Diff(changes);
for(const [label,value] of [["bad scope",{...assessment,scope:"wrong"}],["bad quality",{...assessment,sections:[{...section,quality:"wrong"}]}]] as const) {
  let refused=false; try { snapshotModule.parseEn1998TankShellAssessment(value); } catch { refused=true; }
  if(!refused) throw Error(`TS accepted ${label}`);
  const row=structuredClone(changes); row.tankShellAssessments.inserted[0].row=value;
  if(checkDiff(row)) throw Error(`schema accepted ${label}`);
}
console.log(`Validated ${count} staged snapshots with Ajv root and snapshot schemas and actual TS reader; diff insertion, patch and enum refusals passed.`);

const mutationsPath = `${root}/🧬️mutations`;
const rootMutation = JSON.parse(src.get(`${mutationsPath}/🔣️.json`)!);
const leafSchemas: any[] = [];
const existingLeaves = new Map(Array.from(new Bun.Glob("*/🧬️schema/🔣️.json").scanSync({cwd: mutationsPath, absolute: true})).map(name => { const value=JSON.parse(readFileSync(name,"utf8")); return [value.$id,value]; }));
for (const ref of rootMutation.oneOf) {
  const kind = /\/mutation\/([^/]+)\/schema\.json$/.exec(ref.$ref)?.[1];
  if (!kind) throw Error(`unexpected mutation ref ${ref.$ref}`);
  const found = Array.from(src.entries()).find(([name]) => name.endsWith(`/🛢️${kind}/🧬️schema/🔣️.json`));
  if (found) leafSchemas.push(JSON.parse(found[1]));
  else {
    const leaf = existingLeaves.get(ref.$ref);
    if (!leaf) throw Error(`missing leaf schema ${kind}`);
    leafSchemas.push(leaf);
  }
}
const mutationAjv = new Ajv({strictSchema:true, strictTypes:false, allErrors:true});
mutationAjv.addFormat("double", {type:"number", validate:Number.isFinite});
collect(rootMutation); for(const leaf of leafSchemas) collect(leaf);
for(const keyword of keys) mutationAjv.addKeyword({keyword});
mutationAjv.addSchema(snapshot); for(const leaf of leafSchemas) mutationAjv.addSchema(leaf);
mutationAjv.addSchema(rootMutation); const validateMutation=mutationAjv.getSchema(rootMutation.$id)!;
const leafUrls = new Map<string,string>();
for(const [name, content] of src) if(name.includes("/🛢️") && name.endsWith("/🧬️schema/🟦️.ts")) {
  const code=content.replaceAll("@semio-tech/norm-js/registry/contract",registry).replaceAll("../../../📸️snapshot/🟦️.ts",snapUrl);
  leafUrls.set(name,asModule(code));
}
let rootTS=src.get(`${mutationsPath}/🟦️.ts`)!.replaceAll("@semio-tech/norm-js/registry/contract",registry);
rootTS=rootTS.replace(/from "(\.\/[^"\n]+)"/g,(_match,relative)=>{
  const full = `${mutationsPath}/${relative.slice(2)}`;
  return `from "${leafUrls.get(full) ?? pathToFileURL(`${process.cwd()}/${full}`).href}"`;
});
const mutationModule=await import(asModule(rootTS));
const demonstrations=[
 {mutation:"openTankShellAssessment",index:null,assessment:{...assessment,id:"shell-new",scope:"unconfirmed",rosterSource:"",sections:[]}},
 {mutation:"withdrawTankShellAssessment",assessmentId:"shell-demo"},
 {mutation:"documentTankShellSection",assessmentId:"shell-demo",index:null,section},
 {mutation:"withdrawTankShellSection",assessmentId:"shell-demo",sectionId:"course-1"},
 {mutation:"recordTankShellBasis",assessmentId:"shell-demo",tankId:"tk-1",scope:"unconfirmed",heightM:10},
 {mutation:"recordTankShellRosterEvidence",assessmentId:"shell-demo",source:"updated drawing"},
];
for(const event of demonstrations) {
 if(!validateMutation(event)) throw Error(`root mutation ${event.mutation}: ${JSON.stringify(validateMutation.errors?.filter(e=>e.keyword!=="const").slice(-3))}`);
 mutationModule.parseEn1998Mutation(event);
}
const invalid={...demonstrations[0],assessment};
if(validateMutation(invalid)) throw Error("root schema accepted nonempty opening");
let refused=false; try { mutationModule.parseEn1998Mutation(invalid); } catch { refused=true; }
if(!refused) throw Error("root TS accepted nonempty opening");
console.log(`Authoritative staged mutation union and TS registry accepted ${demonstrations.length} demo payloads and refused nonempty opening.`);

const binaryPath = `${root.replace(/\/🧬️schema$/, "")}/🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio`;
const records = [...src.get(binaryPath)!.matchAll(/^record (\S+) tag=(\d+)$/gm)].map(([,kind,tag])=>[kind,Number(tag)] as const);
if(new Set(records.map(x=>x[1])).size!==records.length) throw Error("duplicate binary tags");
for(const ref of rootMutation.oneOf.slice(0,6)) {
 const kind=/\/mutation\/([^/]+)\/schema\.json$/.exec(ref.$ref)![1];
 const owner=`${mutationsPath}/🛢️${kind}`;
 const descriptor=JSON.parse(src.get(`${owner}/🔣️.json`)!);
 if(descriptor.owner!==owner || descriptor.semanticKind!==kind || !src.has(`${owner}/🦀️.rs`) || records.find(x=>x[0]===kind)?.[1]!==descriptor.binaryTag) throw Error(`incoherent owner ${kind}`);
}
console.log("Six staged leaf source paths, descriptors and unique binary tags agree.");
