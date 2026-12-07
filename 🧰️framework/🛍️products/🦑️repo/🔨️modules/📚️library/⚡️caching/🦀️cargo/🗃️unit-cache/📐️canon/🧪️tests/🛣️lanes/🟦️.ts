/** 🛣️ Contract: one compile requested from two lanes, two checkout roots, two Cargo homes and two wrapper installs is one unit under one key through the real key chain (`workspaceFrameV1`, `canonicalRequestArgumentsV1`, `normalizeRustcArgumentsV1`, `keyEnvironmentV1`, `localKeyV1`), and the number of distinct keys equals an independent Python count.
 * @see ./🐍️.py
 * @see ../📏️concurrent/🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {keyEnvironmentV1,normalizeRustcArgumentsV1,parseRustcUnitV1,unitKeyV1} from "../../../🔏️key/🟦️.ts";
import {canonicalWorkspaceArgumentsV1,remappedNameV1,remapsOfV1,workspaceFrameV1} from "../../../🧭️remap/🟦️.ts";
import {localKeyV1,portableRootsV1} from "../../../🛰️fleet/🪪️identity/🟦️.ts";
import {canonicalRequestArgumentsV1} from "../../🟦️.ts";
import fixture from "../📏️concurrent/🧫️fixtures/🔣️.json";

type Unit=Readonly<{cwd:string;manifest:string;args:readonly string[]}>;
type Place=Readonly<{name:string;root:string;home:string;wrapper:string;lane:string}>;
const places:readonly Place[]=[
 {name:"lane-a",root:"/work",home:"/home/dev",wrapper:"/work/.cache/b/w/a1/semio-unit-cache",lane:"/work/.cache/b/l/pa1b2c3"},
 {name:"lane-b",root:"/work",home:"/home/dev",wrapper:"/work/.cache/b/w/b9/semio-unit-cache",lane:"/work/.cache/b/l/pd4e5f6"},
 {name:"root-c",root:"/srv/checkouts/semio-c",home:"/home/agent",wrapper:"/srv/checkouts/semio-c/.cache/b/w/c0/semio-unit-cache",lane:"/srv/checkouts/semio-c/.cache/b/l/p0c0c0"},
 {name:"root-d",root:"/Users/ueli/work/semio",home:"/Users/ueli",wrapper:"/Users/ueli/work/semio/.cache/b/w/d7/semio-unit-cache.exe",lane:"/Users/ueli/work/semio/.cache/b/l/p7d7d7"},
];
const named=(args:readonly string[],flag:string):string=>args[args.indexOf(flag)+1]!;
const move=(text:string,place:Place):string=>text.replaceAll("/work/ws",place.root+"/ws").replaceAll("/work/out",place.root+"/out").replaceAll("/home/dev",place.home);
const requestOf=(id:string)=>fixture.requests.find(row=>row.id===id)!.units as readonly Unit[];
const keyIn=(unit:Unit,place:Place,portable:boolean):string=>{
 const moved={cwd:move(unit.cwd,place),manifest:move(unit.manifest,place),args:unit.args.map(argument=>move(argument,place))},workspace=place.root+"/ws";
 const frame=workspaceFrameV1({args:moved.args,cwd:moved.cwd,manifest:moved.manifest,workspace,source:parseRustcUnitV1(moved.args).source}),cwd=frame?.cwd??moved.cwd;
 const args=canonicalRequestArgumentsV1(canonicalWorkspaceArgumentsV1(frame?.args??moved.args,cwd),cwd,workspace);
 const environment=keyEnvironmentV1({RUSTC_WRAPPER:place.wrapper,CARGO_ENCODED_RUSTFLAGS:["--remap-path-prefix="+place.root+"=/semio","-Cdebuginfo=0"].join("\u001f"),CARGO_PKG_NAME:named(unit.args,"--crate-name")},place.lane,false);
 const input={toolchain:"toolchain",normalized:normalizeRustcArgumentsV1(args,new Map(),place.lane),sourceSha256:"source:"+named(unit.args,"--crate-name"),externs:[],environment:[...environment,["⟨recorded-name⟩",remappedNameV1(remapsOfV1(args),cwd)] as [string,string]]};
 return portable?localKeyV1(input,portableRootsV1({cwd,workspace,hints:[moved.manifest]})):unitKeyV1(input);
};
const count=(portable:boolean,only:readonly Place[]=places)=>{const rows=new Map<string,Set<string>>();for(const unit of requestOf("A"))for(const place of only){const id=named(unit.args,"--crate-name")+" "+named(unit.args,"--crate-type");(rows.get(id)??rows.set(id,new Set()).get(id)!).add(keyIn(unit,place,portable));}return[...rows.values()].reduce((sum,set)=>sum+set.size,0);};

test("one compile from two lanes and two checkout roots is one key per unit class under the portable key, and the independent Python count agrees",()=>{
 const units=requestOf("A").flatMap(unit=>places.map(place=>({cls:named(unit.args,"--crate-name")+" "+named(unit.args,"--crate-type"),place:place.name,wrapper:place.wrapper,lane:place.lane,root:place.root,home:place.home,args:unit.args.map(argument=>move(argument,place))}))),
  run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"./🐍️.py")],{input:JSON.stringify({units,places}),encoding:"utf8",maxBuffer:1<<26});
 expect(run.status,run.stderr).toBe(0);
 const want=JSON.parse(run.stdout) as {distinct:number;single:number};
 expect(count(true)-count(true,places.slice(0,1))).toBe(want.distinct-want.single);
 expect(want.distinct-want.single).toBe(0);
 expect(count(true)).toBe(count(true,places.slice(0,1)));
});

test("the raw key (no portable roots) differs per place, which is what the portable key removes",()=>{
 expect(count(false)).toBeGreaterThan(count(false,places.slice(0,1)));
 console.log("lanes before="+count(false)+" after="+count(true)+" single="+count(true,places.slice(0,1)));
});
