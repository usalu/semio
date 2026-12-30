/** 🎭️ Law: `repo fleet collect` removes a stage overlay only as `land-overlays` does: one of seven hours with a hand edit stays, an old one goes after what only it holds is rescued, a locked base keeps all; on an invented home only.
 * @see ../../🔌️real/🟦️.ts, ./🔣️.json, ./🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import type {FleetCollectClassOutcomeV1} from "../../🟦️.ts";
import {fleetCollectTextV1} from "../../🟦️.ts";
import {landOverlayBaseV1} from "../../../🚉️land/🏠️overlay-base/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import corpus from "./🔣️.json";

const HOUR=3_600_000;
const oracle=(input:unknown):string[]=>{const run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(input),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};

function machine(locked:boolean){
 const home=realpathSync(mkdtempSync(join(tmpdir(),"tool-overlays-"))),root=join(home,"checkout"),environment={HOME:home};
 mkdirSync(root,{recursive:true});
 const base=landOverlayBaseV1(root,environment,home);
 for(const row of corpus.overlays){
  const folder=join(base,row.name),at=new Date(Date.now()-row.ageHours*HOUR);
  mkdirSync(folder,{recursive:true});writeFileSync(join(folder,".land-overlay"),"1\n");
  if(row.edit)writeFileSync(join(folder,"edit.ts"),row.edit);
  for(const path of[...row.edit?[join(folder,"edit.ts")]:[],join(folder,".land-overlay"),folder])utimesSync(path,at,at);
 }
 if(locked){mkdirSync(join(base,"hand-edits-keep.lock"));writeFileSync(join(base,"hand-edits-keep.lock","pid"),String(process.pid));}
 const collect=(dryRun:boolean):FleetCollectClassOutcomeV1=>{const run=spawnSync(process.execPath,[join(import.meta.dir,"🧒️collect.ts"),root,home,dryRun?"dry":"run"],{env:{...process.env,HOME:home},encoding:"utf8",timeout:60_000});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout.trim().split("\n").at(-1)!);};
 return{home,base,collect};
}
const rescued=(home:string):string=>{try{return readdirSync(join(home,".l",".r"),{recursive:true,encoding:"utf8"}).filter(path=>path.endsWith("edit.ts")).map(path=>readFileSync(join(home,".l",".r",path),"utf8")).join("\n");}catch{return"";}};

const gone=(base:string):string[]=>corpus.overlays.filter(row=>!existsSync(join(base,row.name))).map(row=>row.name).sort();
const on=(locked:boolean,body:(box:ReturnType<typeof machine>)=>void)=>()=>{const box=machine(locked);try{body(box);}finally{rmSync(box.home,{recursive:true,force:true});}};

test("an overlay of seven hours with a hand edit stays",on(false,box=>{
 box.collect(false);
 expect(existsSync(join(box.base,"st-law-000003","edit.ts")),"the hand edit of seven hours ago").toBe(true);
}),120_000);

test("old stage overlays go only after what only they hold is rescued, the newest stay",on(false,box=>{
 const expected=oracle({...corpus,locked:false}),outcome=box.collect(false);
 expect(gone(box.base)).toEqual(expected);
 expect((outcome.items??[]).map(item=>item.path).sort()).toEqual(expected);
 for(const row of corpus.overlays)if(row.edit&&expected.includes(row.name))expect(rescued(box.home),row.name).toContain(row.edit);
}),120_000);

test("a locked base keeps every stage overlay",on(true,box=>{
 box.collect(false);
 expect(gone(box.base)).toEqual(oracle({...corpus,locked:true}));
}),120_000);

test("a preview removes nothing",on(false,box=>{
 box.collect(true);
 expect(gone(box.base)).toEqual([]);
}),120_000);

test("the reasons of the land rule are told in English and German",()=>{
 for(const language of["en","de"] as const)for(const name of["land-rule","land-rule-preview"])expect(fleetCollectTextV1(language,`reason.${name}`),name).not.toContain(`reason.${name}`);
});
