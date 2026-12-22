import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {homedir} from "node:os";
import {join, resolve} from "node:path";
import {checkoutSnapshotBaseV1} from "../../../../../🏗️build/📸️checkout-snapshot/🟦️.ts";
import {encodeCargoProvenanceV1} from "../../🟦️.ts";
import {completedCargoClosureRosterV1} from "../📋️inventory/🟦️.ts";
import {inspectCompletedCargoRetainedWorkspaceV1, readCompletedCargoRetainedIndexV1} from "../📥️reading/🟦️.ts";
import cases from "./retained-workspace-cases.json" with {type:"json"};

test("retained Cargo packet recognizes the configured and default snapshot locations of its workspace",async()=>{
 const workspace=resolve(process.cwd()), foreign=join(workspace,"foreign-workspace"), id="0123456789ab";
 const previous=process.env.SEMIO_LAND_CACHE, configured=join(homedir(),".l");
 const environment={...process.env,SEMIO_LAND_CACHE:configured}, defaults={...process.env,SEMIO_LAND_CACHE:undefined};
 const at=(live:string,env:NodeJS.ProcessEnv)=>join(checkoutSnapshotBaseV1(live,env),id);
 const locations={live:workspace,configured:at(workspace,environment),default:at(workspace,defaults),foreignConfigured:at(foreign,environment),foreignDefault:at(foreign,defaults),arbitrary:join(workspace,id)};
 const digest=(value:Uint8Array)=>createHash("sha256").update(value).digest("hex");
 const encode=(value:unknown)=>new TextEncoder().encode(JSON.stringify(value));
 const db=new Database(":memory:");
 try{
  db.exec("create table locations(path text primary key)");
  for(const path of [locations.live,locations.configured,locations.default])db.query("insert into locations values(?)").run(path);
  process.env.SEMIO_LAND_CACHE=configured;
  for(const {location, expected} of cases){
   const root=locations[location as keyof typeof locations];
   const origin={version:1 as const,workspace:root,mode:"prototype" as const,manifest:join(root,"Cargo.toml"),cwd:root,buildDirectory:join(root,"build"),targetDirectory:join(root,"target"),cargoHome:join(root,"cargo")};
   const observation={version:1 as const,manifest:origin.manifest,cwd:root,command:"cargo",args:["build"],buildDirectory:origin.buildDirectory,builtAtMs:1,status:0,cancelled:false,observedAtMs:2,units:[{message:{target:{kind:["bin"]}},observedAtMs:2,depInfo:[],inputs:[],artifacts:[]}],buildScripts:[],buildResources:[],compilerResources:[],compilerResourceRoot:null,invocationInputs:[]};
   const receipt=new TextEncoder().encode(await encodeCargoProvenanceV1(observation));
   const rows=completedCargoClosureRosterV1(observation,origin);
   const index=encode({version:1,origin,receipt:{path:"receipt.json",sha256:digest(receipt),bytes:receipt.byteLength},rows,files:[]});
   const match=db.query<{matches:number},[string]>("select exists(select 1 from locations where path=?) as matches").get(root)?.matches===1;
   expect(match?"matching":"foreign",location).toBe(expected);
   expect(inspectCompletedCargoRetainedWorkspaceV1(index,receipt,workspace,"prototype").kind,location).toBe(expected);
   if(match)expect(readCompletedCargoRetainedIndexV1(index,receipt,workspace,"prototype").origin.workspace).toBe(root);
   else expect(()=>readCompletedCargoRetainedIndexV1(index,receipt,workspace,"prototype")).toThrow("Actual retained compiler origin or unchanged receipt differs");
  }
 }finally{
  if(previous===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=previous;
  db.close();
 }
});
