import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import fixture from "../🧫️fixtures/🔀️partition.json" with {type:"json"};
import {sealedTreesCoherentV1,sealedTreesIncoherenceV1} from "../../🔀️partition/🟦️.ts";

type Case={door:Record<string,string>;kernel:Record<string,string>;doorAbsent?:string[];kernelAbsent?:string[];coherent:boolean;path:string|null};
const tree=(files:Readonly<Record<string,string|undefined>>,absent:readonly string[]=[])=>({files:Object.entries(files).flatMap(([path,digest])=>digest===undefined?[]:[[path,digest,"stamp"] as const]),directories:[],listings:[],absent:[...absent]});

test("authenticated partitions agree on every shared source and name the first path they disagree on",()=>{for(const row of fixture.cases as Case[]){const door=tree(row.door,row.doorAbsent),kernel=tree(row.kernel,row.kernelAbsent);expect(sealedTreesCoherentV1(door as never,kernel as never)).toBe(row.coherent);expect(sealedTreesIncoherenceV1(door as never,kernel as never)??null).toBe(row.path);}});

test("the vectors are the output of the independent Python oracle",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("../🧫️fixtures/🔀️partition.json",import.meta.url))],{encoding:"utf8"});
 expect(run.status).toBe(0);expect(JSON.parse(run.stdout)).toEqual(fixture);
});
