import {mkdirSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {Blockers,type Blocker} from "../../../🟦️.ts";
import {listQuery,ranked,runStep} from "../🔬️steps/🟦️.ts";

type Json=any;
export type Scenario={id:string;now:number;steps:Json[];queries:Json[]};

/** 📥️ The scenarios fixture of the module; the harness hands the same file through `shared://📥️scenarios.json`. */
export const fixture=(read:(uri:string)=>Uint8Array,uri="shared://📥️scenarios.json"):Json=>JSON.parse(new TextDecoder().decode(read(uri)));
export const fixturePath=(name:string):string=>join(import.meta.dirname,"..","..","🧫️fixtures",name);
export const fixtureFile=(name:string):Json=>JSON.parse(readFileSync(fixturePath(name),"utf8"));

/** 🗂️ A scenario of the scenarios fixture and an empty working directory for it. */
export function scenario(spec:Json,id:string,workDir:string):{found:Scenario;dir:string}{
 const found=spec.scenarios.find((item:Scenario)=>item.id===id);
 if(found===undefined)throw new Error("unknown scenario");
 const dir=join(workDir,id);
 rmSync(dir,{recursive:true,force:true});mkdirSync(dir,{recursive:true});
 return {found,dir};
}

/** ▶️ A scenario applied step by step: the scenario, every step answer, a reader handle and the scenario time. */
export function runScenario(spec:Json,id:string,workDir:string):{found:Scenario;results:Json[];reader:Blockers;now:number}{
 const {found,dir}=scenario(spec,id,workDir);
 return {found,results:found.steps.map(step=>runStep(dir,step)),reader:new Blockers(dir,"g1-reader"),now:found.now};
}

/** 📚️ The ids and scores every query of a scenario answers. */
export const queried=(found:Scenario,reader:Blockers,now:number):Json[]=>found.queries.map(filter=>ranked(reader.list(listQuery(filter),now).blockers));

/** 🔢️ The rows every status lists at a scenario time, as the schema's `BlockerList`. */
export const allRows=(reader:Blockers,now:number):Blocker[]=>reader.list({},now).blockers;

/** 🧾️ The events every origin stream of a reader holds, by origin. */
export function eventsByOrigin(reader:Blockers):Record<string,{sequence:number;kind:string;data:unknown}[]>{
 const events:Record<string,{sequence:number;kind:string;data:unknown}[]>={};
 for(const record of reader.events())(events[record.origin]??=[]).push({sequence:record.sequence,kind:record.kind,data:record.data});
 return events;
}
