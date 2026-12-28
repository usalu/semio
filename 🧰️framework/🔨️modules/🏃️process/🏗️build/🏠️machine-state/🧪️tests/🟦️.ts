import {afterEach,beforeEach,describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {MACHINE_STATE_PROTOCOL_V1,machinePathV1,machineStateDirectoryV1,machineStateIdentityV1,machineStateUnindexedV1} from "../🟦️.ts";
import {machinePathV1 as bootstrapMachinePathV1} from "../🟨️.mjs";
import fixture from "./🧫️fixtures/spotlight.json" with {type:"json"};
import identityRows from "./🧫️fixtures/identity.json" with {type:"json"};

const name=MACHINE_STATE_PROTOCOL_V1.environment,saved=process.env[name];
const rootNames=MACHINE_STATE_PROTOCOL_V1.shared.rootEnvironments,rootsSaved=rootNames.map(key=>process.env[key]);
beforeEach(()=>{for(const key of rootNames)delete process.env[key];});
afterEach(()=>{rootNames.forEach((key,at)=>{const value=rootsSaved[at];if(value===undefined)delete process.env[key];else process.env[key]=value;});});
const liveName=MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment,liveSaved=process.env[liveName];
beforeEach(()=>{delete process.env[liveName];});
afterEach(()=>{if(saved===undefined)delete process.env[name];else process.env[name]=saved;if(liveSaved===undefined)delete process.env[liveName];else process.env[liveName]=liveSaved;});

/** 🏠️ The machine state root is one injectable directory resolved in one place; without a declaration every path is `join`. */
describe("machine state root",()=>{
 test("without a declaration machinePathV1 is join",()=>{
  delete process.env[name];
  for(const segments of [[".cache","f","ready"],[".cache/b/l/m/data"],[".nx","workspace-data"],["📋️project.json"],[".cache"],[]])expect(machinePathV1("/work/tree",...segments)).toBe(join("/work/tree",...segments));
 });
 test("a declared absolute directory stands for .cache and its nx child for .nx",()=>{
  process.env[name]="/machines/one";
  expect(machinePathV1("/work/tree",".cache")).toBe("/machines/one");
  expect(machinePathV1("/work/tree",".cache","f","ready")).toBe(join("/machines/one","f","ready"));
  expect(machinePathV1("/work/tree",".cache/b/l/m/data")).toBe(join("/machines/one","b","l","m","data"));
  expect(machinePathV1("/work/tree",".nx","workspace-data")).toBe(join("/machines/one","nx","workspace-data"));
  expect(machinePathV1("/work/tree","./.cache//f/")).toBe(join("/machines/one","f"));
 });
 test("sources and similar names stay in the checkout",()=>{
  process.env[name]="/machines/one";
  for(const segments of [["📋️project.json"],[".cachebust","x"],["src",".cache"],[".nxignore"],[".🧬semio","x"]])expect(machinePathV1("/work/tree",...segments)).toBe(join("/work/tree",...segments));
 });
 test("an empty, relative or overlong declaration is no declaration",()=>{
  for(const value of ["","state","./state","/"+"x".repeat(MACHINE_STATE_PROTOCOL_V1.maximumDirectoryCharacters)]){process.env[name]=value;expect(machineStateDirectoryV1()).toBeUndefined();expect(machinePathV1("/work/tree",".cache","f")).toBe(join("/work/tree",".cache","f"));}
 });
 test("a root inside the declared directory keeps its own state",()=>{
  process.env[name]="/machines/one";
  expect(machinePathV1("/machines/one/test-sandbox/r1",".cache","b","r")).toBe(join("/machines/one/test-sandbox/r1",".cache","b","r"));
  expect(machinePathV1("/machines/one",".cache","b")).toBe(join("/machines/one",".cache","b"));
  expect(machinePathV1("/machines/onetwo",".cache","b")).toBe(join("/machines/one","b"));
 });
 test("a root whose own .cache is the declared directory keeps all its state, .nx included",()=>{
  process.env[name]="/work/tree/.cache";
  for(const segments of [[".cache","b"],[".nx","installation"]])expect(machinePathV1("/work/tree",...segments)).toBe(join("/work/tree",...segments));
  expect(machinePathV1("/work/tree/s/1",".nx","installation")).toBe(join("/work/tree/.cache","nx","installation"));
 });
 test("the declaration is read from the environment it is given",()=>{
  expect(machineStateDirectoryV1({[name]:"/a/b/"})).toBe("/a/b/");
  expect(machineStateDirectoryV1({})).toBeUndefined();
 });
});

test("authored machine state routing vectors", async()=>{
 const {default:fixture}=await import("./🧫️fixtures/routing.json",{with:{type:"json"}});
 const base=process.platform==="win32"?"C:\\":"/";
 for(const row of fixture){
  const root=join(base,row.root),given=row.stateLength===undefined?(row.relative?row.state!:join(base,row.state!)):base+"é".repeat(row.stateLength-base.length);
  process.env[name]=given;
  const [authority,...tail]=row.expected.split("/");
  const expected=join(authority==="$state"?given:root,...tail);
  expect(machinePathV1(root,...row.segments)).toBe(expected);
  expect(bootstrapMachinePathV1(root,...row.segments)).toBe(expected);
 }
});

test("the bootstrap keeps the actual dependency generation on the live side of a source snapshot",()=>{
 const base=process.platform==="win32"?"C:\\":"/";
 const root=join(base,"snapshot"),live=join(base,"live");
 delete process.env[name];
 process.env[liveName]=live;process.env[rootNames[0]!]=root;
 for(const [authority,segments] of [[live,[".cache","b","d","m","generation"]],[root,["package.json"]]] as const){
  const expected=join(authority,...segments);
  expect(machinePathV1(root,...segments)).toBe(expected);
  expect(bootstrapMachinePathV1(root,...segments)).toBe(expected);
 }
});

/** 🧯️ The incident of 26 December: a test in a run from a source snapshot asked for a partition of its temporary folder, got the live one and emptied its anchor. Every shape a run starts in, against an invented live tree: only the root the run names shares live state, every other folder keeps its own, also through symbolic links. */
describe("only the named root of a run shares the state of the live tree",()=>{
 const scratch=[".cache","scratch","59439-process-lj0c6Y","fleet-storage-O62s9g"],partition=[".cache","b","p"],shapes=[
  {name:"a source snapshot",marker:true,live:true,state:true,receipt:false},{name:"a source snapshot without a state directory",marker:true,live:true,state:false},{name:"a source snapshot that lost its marker",marker:false,live:true,state:true},{name:"a stage or landing overlay",marker:false,live:false,state:true},{name:"a run that only the receipt names, as repo run",marker:true,live:true,state:true,receipt:true},
 ];
 for(const shape of shapes)for(const linked of ["nothing","scratch","workspace"] as const)test(`${shape.name}, linked: ${linked}`,()=>{
  const parent=mkdtempSync(join(tmpdir(),"incident-")),live=join(parent,"live"),place=join(parent,"lane"),workspace=linked==="workspace"?join(parent,"spelled"):place;
  try{
   for(const folder of [join(live,...partition,"m"),join(live,...scratch),join(place,".cache"),join(parent,"beside")])mkdirSync(folder,{recursive:true});
   writeFileSync(join(live,...partition,"fixed.dir"),"anchor");
   if(linked==="scratch")symlinkSync(join(live,".cache","scratch"),join(place,".cache","scratch"),"junction");else mkdirSync(join(place,...scratch),{recursive:true});
   if(linked==="workspace")symlinkSync(place,workspace,"junction");
   for(const [key,value] of [["SEMIO_SOURCE_SNAPSHOT",shape.marker?"sha256:0":undefined],[liveName,shape.live?live:undefined],[name,shape.state?join(live,".cache"):undefined],...rootNames.map(key=>[key,"receipt" in shape&&shape.receipt?undefined:workspace] as const),["SEMIO_SOURCE_SNAPSHOT_RECEIPT","receipt" in shape&&shape.receipt?workspace+".receipt.json":undefined]] as const)if(value===undefined)delete process.env[key];else process.env[key]=value;
   for(const resolved of [machinePathV1,bootstrapMachinePathV1]){
    for(const own of [join(workspace,...scratch),join(place,...scratch),join(live,...scratch),join(workspace,"nested"),join(parent,"beside")]){
     const anchor=join(resolved(own,...partition),"fixed.dir");
     expect(anchor,own).toBe(join(own,...partition,"fixed.dir"));mkdirSync(join(own,...partition),{recursive:true});writeFileSync(anchor,"");
     if(shape.state)expect(resolved(own,".cache","f","x"),own).toBe(join(own,".cache","f","x"));
    }
    expect(readFileSync(join(live,...partition,"fixed.dir"),"utf8")).toBe("anchor");
    for(const root of [workspace,place])expect(resolved(root,...partition),root).toBe(join(live,...partition));
    expect(resolved(live,...partition)).toBe(join(live,...partition));
   }
  }finally{delete process.env.SEMIO_SOURCE_SNAPSHOT;delete process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT;rmSync(parent,{recursive:true,force:true});}
 });
});

test("a process that names an overlay and declares a state directory elsewhere gets the own state of every other tree it asks for, the live one too",()=>{
 const base=process.platform==="win32"?"C:\\":"/",state=join(base,"state"),overlay=join(base,"overlay"),live=join(base,"live");
 delete process.env[liveName];process.env[name]=state;process.env[rootNames[0]!]=overlay;
 for(const resolved of [machinePathV1,bootstrapMachinePathV1]){
  expect(resolved(overlay,".cache","b","l","m")).toBe(join(state,"b","l","m"));
  expect(resolved(live,".cache","b","l","m")).toBe(join(live,".cache","b","l","m"));
 }
});

test("a run on a source snapshot that names no root is refused in both languages, except for the live tree itself",()=>{
 const base=process.platform==="win32"?"C:\\":"/",live=join(base,"live"),lane=join(base,"lanes","repo-1"),receipt=process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT;
 delete process.env[name];delete process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT;process.env[liveName]=live;
 try{
  for(const resolved of [machinePathV1,bootstrapMachinePathV1]){
   expect(()=>resolved(lane,".cache","b","l","m")).toThrow(/nothing was opened.* \/ .*nichts wurde geöffnet/u);
   expect(resolved(live,".cache","b","l","m")).toBe(join(live,".cache","b","l","m"));
   expect(resolved(lane,"package.json")).toBe(join(lane,"package.json"));
  }
 }finally{if(receipt===undefined)delete process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT;else process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT=receipt;}
});

const oracle=`import pathlib,sys
root=pathlib.Path(sys.argv[1]);marker=sys.argv[2]
root.mkdir(parents=True,exist_ok=True);(root/marker).touch()`;

/** 🛸️ Spotlight exclusion of machine-local roots: every case of the language-agnostic fixture is checked against an independent Python oracle that makes the same marker. */
describe("machine state spotlight exclusion",()=>{
 for(const row of fixture.cases)test(row.name,()=>{
  const parent=mkdtempSync(join(tmpdir(),"spotlight-")),root=join(parent,"root");
  try{
   if(row.prepare!=="absent")mkdirSync(root);
   if(row.prepare==="marked")writeFileSync(join(root,fixture.marker),"");
   expect(machineStateUnindexedV1(root,row.platform)).toBe(row.created);
   expect(existsSync(join(root,fixture.marker))).toBe(row.marked);
   expect(machineStateUnindexedV1(root,row.platform)).toBe(row.created);
   if(row.marked){
    const expected=join(parent,"expected"),run=spawnSync("python3",["-I","-c",oracle,expected,fixture.marker]);
    expect(run.status).toBe(0);
    expect(statSync(join(root,fixture.marker)).size).toBe(statSync(join(expected,fixture.marker)).size);
   }
  }finally{rmSync(parent,{recursive:true,force:true});}
 });
 test("the marker is exactly the one of the protocol and a failing root never throws",()=>{
  expect(MACHINE_STATE_PROTOCOL_V1.spotlightMarker).toBe(fixture.marker);
  expect(machineStateUnindexedV1("/dev/null/x","darwin")).toBe(false);
 });
});

/** 🪪️ One state is one service identity: a declaration that names the checkout's own `.cache` is the absence of a declaration, whichever way it is spelled; the Rust twin runs the same rows. */
describe("machine state identity",()=>{
 for(const row of identityRows)test(row.name,()=>{
  expect(machineStateIdentityV1(row.root,row.state===null?{}:{[name]:row.state})).toBe(row.expected??undefined);
 });
});
