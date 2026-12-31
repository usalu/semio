/** 🧪️ The names check of the compile gate: the shared cases through the real search for importers (also decided by the Python oracle), no worker asked for a red one, and the guard holding and releasing the real case. Temporary folders, no fleet.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {typescriptFactsV1} from "../../../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {conflictedV1} from "../../../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {groupEventsV1,openGroupsV1,releaseCountsV1} from "../../../🟦️.ts";
import {guardStateV1,guardTurnV1} from "../../../🛡️guard/🟦️.ts";
import {runGateV1} from "../../🟦️.ts";
import {compileGateV1} from "../../🚪️release/🟦️.ts";
import {gateFleetPortsV1} from "../../🛰️fleet/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"gate-names-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};

type Case=Readonly<{name:string;files:Readonly<Record<string,string>>;members:readonly string[];previous:Readonly<Record<string,string|null>>;expected:readonly Readonly<{path:string;reason:string}>[]}>;
const cases=fixture.cases as unknown as readonly Case[];

/** 🔌️ The real fleet port over a temporary tree; a worker would only be a failure of the test. */
function portsV1(root:string,given:Case,asked:string[]){
 const ports=gateFleetPortsV1({root,environment:{},members:given.members,published:()=>null,previous:path=>given.previous[path],scripts:()=>Object.keys(given.files)});
 return{...ports,run:async()=>{asked.push("run");return{kind:"done" as const,errors:[],blocked:[]};}};
}

test.each(cases.map(row=>[row.name,row] as const))("%s",async(_,row)=>{
 const root=temp(),asked:string[]=[];
 for(const[path,text]of Object.entries(row.files))write(root,path,text);
 const ports=portsV1(root,row,asked);
 expect(await ports.names!(row.members,new AbortController().signal)).toEqual(row.expected as never);
 const verdict=await runGateV1({group:"g",members:row.members},ports,new AbortController().signal);
 expect([verdict.kind,verdict.reason==="names",asked.length>0]).toEqual(row.expected.length?["red",true,false]:["passed",false,asked.length>0]);
});

test("the cases match the schema and the Python oracle decides them the same way",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/NamesFixture"});
 expect([check(fixture),check.errors??[]]).toEqual([true,[]]);
 const ran=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect([ran.status,ran.stdout.trim()]).toEqual([0,`${fixture.cases.length} cases, 0 failed`]);
});

test("the guard holds a renamed export whose importer stayed behind, names all three and lets both leave together",async()=>{
 const root=temp(),state=guardStateV1(),earlier:Record<string,string>={"m/cone.ts":"export const conicalCap=1;\n","m/analytic.ts":'import {conicalCap} from "./cone.ts";\nexport const area=conicalCap;\n'};
 for(const[path,text]of Object.entries(earlier))write(root,path,text);
 const gate=compileGateV1(root,members=>portsV1(root,{name:"",files:earlier,members,previous:earlier,expected:[]},[]));
 const turn=(atMs:number,changed:readonly string[]=[])=>{state.dirty=true;return guardTurnV1(root,state,changed,typescriptFactsV1,{now:()=>atMs,holds:true,compile:gate});};
 const answered=()=>new Promise<void>(done=>gate.changed(done));
 write(root,"m/cone.ts","export const sectionCone=1;\n");
 turn(1000,["m/cone.ts"]);turn(9000);await answered();
 const[notice]=turn(10_000);
 expect([notice!.event,notice!.path,notice!.missing,notice!.causes![0]!.reason]).toEqual(["held","m/analytic.ts",["m/cone.ts (conicalCap)"],"compile-error"]);
 expect(notice!.line.de).toContain("m/analytic.ts");
 turn(90_000_000);
 expect([conflictedV1(root,"m/cone.ts"),openGroupsV1(groupEventsV1(root))[0]!.held]).toEqual([true,"compile"]);
 write(root,"m/analytic.ts",'import {sectionCone} from "./cone.ts";\nexport const area=sectionCone;\n');
 turn(90_001_000,["m/analytic.ts"]);turn(90_010_000);await answered();
 turn(90_020_000);
 expect([conflictedV1(root,"m/cone.ts"),conflictedV1(root,"m/analytic.ts"),releaseCountsV1(groupEventsV1(root)).at(-1)!.passed]).toEqual([false,false,1]);
 gate.stop();
},30_000);

