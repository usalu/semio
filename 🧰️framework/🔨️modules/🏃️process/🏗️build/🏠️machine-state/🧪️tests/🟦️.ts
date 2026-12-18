import {afterEach,beforeEach,describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {MACHINE_STATE_PROTOCOL_V1,machinePathV1,machineStateDirectoryV1,machineStateIdentityV1,machineStateUnindexedV1} from "../🟦️.ts";
import {machinePathV1 as bootstrapMachinePathV1} from "../🟨️.mjs";
import fixture from "./🧫️fixtures/spotlight.json" with {type:"json"};
import identityRows from "./🧫️fixtures/identity.json" with {type:"json"};

const name=MACHINE_STATE_PROTOCOL_V1.environment,saved=process.env[name];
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
 process.env[liveName]=live;
 for(const [authority,segments] of [[live,[".cache","b","d","m","generation"]],[root,["package.json"]]] as const){
  const expected=join(authority,...segments);
  expect(machinePathV1(root,...segments)).toBe(expected);
  expect(bootstrapMachinePathV1(root,...segments)).toBe(expected);
 }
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
