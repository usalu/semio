/** 🧱️ Atomic empty-document IFC wall authoring. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import Ajv from "ajv";
import cases from "./wall-cases.json";
import schema from "./wall.schema.json";
import {parseIfc4x3Step,writeIfc4x3Step} from "../../🚪️io/step.ts";
import {extractIfc4x3Triangles} from "../../🚪️io/geometry.ts";
import {validateIfc4x3Express} from "../⚖️validation/population.ts";
import {IfcEditHistory} from "../🧬️mutations/🟦️.ts";
import {createIfc4x3WallDiff} from "./wall.ts";
const blank=async()=>parseIfc4x3Step(await readFile(new URL("../../✏️editor/blank.ifc",import.meta.url),"utf8"));
const input=()=>({...cases,firstId:BigInt(cases.firstId)});
test("neutral command is closed and domain-limited",()=>{const validate=new Ajv().compile(schema);expect(validate(cases)).toBe(true);expect(validate({...cases,extra:true})).toBe(false);});
test("one atomic wall history preserves blank header and reverses",async()=>{const source=await blank(),before=structuredClone(source),history=await IfcEditHistory.create(source),diff=createIfc4x3WallDiff(source,input());expect(source).toEqual(before);await history.executeAsync({mutation:"applyDiff",diff},0);const snapshot=history.snapshot,validation=await validateIfc4x3Express(snapshot);expect([validation.complete,validation.valid,validation.diagnostics.length]).toEqual([true,true,0]);expect(snapshot.header).toEqual(before.header);expect(snapshot.entities.filter(e=>e.name==="IFCWALL")).toHaveLength(1);const mesh=await extractIfc4x3Triangles(snapshot);expect(mesh.artifact).toHaveLength(1);expect(mesh.artifact![0]!.indices).toHaveLength(36);expect(await parseIfc4x3Step(await writeIfc4x3Step(snapshot))).toEqual(snapshot);await history.undoAsync(1);expect(history.snapshot).toEqual(before);await history.redoAsync(2);expect(history.snapshot).toEqual(snapshot);expect(()=>createIfc4x3WallDiff(snapshot,input())).toThrow();});
test("invalid dimensions, identity collisions and overflow refuse",async()=>{const source=await blank();for(const n of [0,-1,Infinity,NaN])expect(()=>createIfc4x3WallDiff(source,{...input(),length:n})).toThrow();expect(()=>createIfc4x3WallDiff(source,{...input(),guids:{...input().guids,wall:input().guids.project}})).toThrow();expect(()=>createIfc4x3WallDiff(source,{...input(),firstId:18446744073709551615n})).toThrow();});

test("explicit localized spatial names survive authoring",async()=>{const source=await blank(),spatialNames={project:"Projekt",site:"Grundstück",building:"Gebäude",storey:"Geschoss"},diff=createIfc4x3WallDiff(source,{...input(),spatialNames});const names=diff.entities!.added!.map(row=>row.entity).filter(row=>["IFCPROJECT","IFCSITE","IFCBUILDING","IFCBUILDINGSTOREY"].includes(row.name)).map(row=>row.args[2]);expect(names).toEqual(Object.values(spatialNames).map(value=>({kind:"string",value})));expect(()=>createIfc4x3WallDiff(source,{...input(),spatialNames:{...spatialNames,site:"x".repeat(256)}})).toThrow();});

test("cancelled and stale publication cannot apply wall graph",async()=>{const source=await blank(),history=await IfcEditHistory.create(source),diff=createIfc4x3WallDiff(source,input()),abort=new AbortController();abort.abort();await expect(history.executeAsync({mutation:"applyDiff",diff},0,{signal:abort.signal})).rejects.toThrow();expect(history.snapshot).toEqual(source);await expect(history.executeAsync({mutation:"applyDiff",diff},1)).rejects.toThrow();expect(history.snapshot).toEqual(source);});
