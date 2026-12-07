/** 📏️ Contract: four concurrent Cargo requests on one small workspace (a build, a check, a build from a standalone workspace that depends on the same crates by path, a release build), captured as the rustc command lines of real Cargo, compile fewer distinct units through the real key (`workspaceFrameV1`, `normalizeRustcArgumentsV1`, `unitKeyV1`, the portable roots) once the canonical request shape applies, and the count equals an independent Python count.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {normalizeRustcArgumentsV1,parseRustcUnitV1,unitKeyV1} from "../../../🔏️key/🟦️.ts";
import {canonicalWorkspaceArgumentsV1,remappedNameV1,remapsOfV1,workspaceFrameV1} from "../../../🧭️remap/🟦️.ts";
import {portableRootsV1,portableTextV1} from "../../../🛰️fleet/🪪️identity/🟦️.ts";
import {canonicalRequestArgumentsV1} from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type Unit=Readonly<{cwd:string;manifest:string;args:readonly string[]}>;
const workspace=fixture.workspace;
const named=(args:readonly string[],flag:string):string=>args[args.indexOf(flag)+1]!;
const classOf=(unit:Unit):string=>named(unit.args,"--crate-name")+" "+named(unit.args,"--crate-type");
const framed=(unit:Unit)=>{const frame=workspaceFrameV1({args:unit.args,cwd:unit.cwd,manifest:unit.manifest,workspace,source:parseRustcUnitV1(unit.args).source});return{cwd:frame?.cwd??unit.cwd,args:canonicalWorkspaceArgumentsV1(frame?.args??unit.args,frame?.cwd??unit.cwd)};};
const keyOf=(unit:Unit,canonical:boolean):string=>{
 const base=framed(unit),args=canonical?canonicalRequestArgumentsV1(base.args,base.cwd,workspace):base.args,roots=portableRootsV1({cwd:base.cwd,workspace});
 return unitKeyV1({toolchain:"toolchain",normalized:normalizeRustcArgumentsV1(args,new Map(),undefined).map(argument=>portableTextV1(argument,roots)),sourceSha256:"source:"+named(unit.args,"--crate-name"),externs:[],environment:[["⟨recorded-name⟩",remappedNameV1(remapsOfV1(args),base.cwd)]]});
};
const distinct=(canonical:boolean,requests:readonly {units:readonly Unit[]}[]):number=>{
 const classes=new Map<string,Set<string>>();
 for(const request of requests)for(const unit of request.units)(classes.get(classOf(unit))??classes.set(classOf(unit),new Set()).get(classOf(unit))!).add(keyOf(unit,canonical));
 return[...classes.values()].reduce((sum,keys)=>sum+keys.size,0);
};
const requests=fixture.requests as readonly {id:string;label:string;units:readonly Unit[]}[];

test("concurrent requests A, B, C, D compile fewer distinct units under the canonical request shape, and the independent Python count agrees",()=>{
 const units=requests.flatMap(request=>request.units.map(unit=>({cls:classOf(unit),workspace,...framed(unit)}))),run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"./🐍️.py")],{input:JSON.stringify({units}),encoding:"utf8",maxBuffer:1<<26});
 expect(run.status,run.stderr).toBe(0);
 const want=JSON.parse(run.stdout) as {before:number;after:number},before=distinct(false,requests),after=distinct(true,requests);
 expect({before,after}).toEqual(want);
 expect(before).toBe(EXPECTED.before);
 expect(after).toBe(EXPECTED.after);
});

test("two requests that differ only in the frame (a member and the path dependency of another workspace) and a library built as a normal unit and as a host dependency are one key each",()=>{
 const find=(id:string,crate:string)=>requests.find(row=>row.id===id)!.units.filter(unit=>named(unit.args,"--crate-name")===crate&&named(unit.args,"--crate-type")==="lib");
 const [member]=find("A","kdcore"),[dependency]=find("C","kdcore");
 expect(keyOf(member!,false)).not.toBe(keyOf(dependency!,false));
 expect(keyOf(member!,true)).toBe(keyOf(dependency!,true));
 const [target,host]=find("A","kdshared");
 expect(target!.args.join(" ")).not.toBe(host!.args.join(" "));
 expect(keyOf(target!,false)).not.toBe(keyOf(host!,false));
 expect(keyOf(target!,true)).toBe(keyOf(host!,true));
});

test("a check and a build of one crate stay two units (the request kind is an open class), and so do two optimization levels",()=>{
 const unit=(id:string,crate:string)=>requests.find(row=>row.id===id)!.units.find(row=>named(row.args,"--crate-name")===crate&&named(row.args,"--crate-type")==="lib"&&!row.args.some(argument=>argument.startsWith("--emit=")&&false))!;
 expect(keyOf(unit("A","kdcore"),true)).not.toBe(keyOf(unit("B","kdcore"),true));
 expect(keyOf(unit("A","kdcore"),true)).not.toBe(keyOf(unit("D","kdcore"),true));
});

const EXPECTED={before:20,after:15};
