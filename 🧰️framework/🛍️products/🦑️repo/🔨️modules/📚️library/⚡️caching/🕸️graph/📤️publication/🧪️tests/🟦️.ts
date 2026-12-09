import{createIssuedResourceControlV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {test,expect} from "bun:test";
import {readFile,mkdir,writeFile,lstat,rename,symlink,unlink} from "node:fs/promises";
import {dirname,join} from "node:path";
import {createHash} from "node:crypto";
import {existsSync} from "node:fs";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {setTimeout as delay} from "node:timers/promises";
import fixture from "./🧫️fixtures/🔣️.json";
import staleFixture from "./🧫️fixtures/stale.json";
import staleSchema from "./🧫️fixtures/stale.schema.json";
import {manifestEnvironmentV1,manifestWriteV1,retainManifestGateV1} from "../../../../🏗️build/📸️snapshot/📜️manifest/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import {withGraphPublicationNodeV1,withGraphPublicationTestRuntimeV1,withGraphPublicationFixtureInvocationV1} from "./📦️transaction/🟦️.ts";
import {withGraphPublicationLeaseV1,publishGraphGenerationV1,type GraphPublicationLeaseV1} from "../🟦️.ts";
import {stretchedBudgetMillisecondsV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import {withNxGraphFixtureV1} from "./../../../💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️store/🟦️.ts";
import {withRepositoryCacheStoreV1} from "./../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {advanceScriptInvocation} from "./../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "./../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {writeSelectedGraphPublisherReceiptV1} from "../../🔏️seal/🎯️selection/📤️publisher/🟦️.ts";
import{privateRepositoryWorkspaceV1}from"../../../../🧪️testing/🧫️private-repository/🟦️.ts";
const repository=await privateRepositoryWorkspaceV1();
const names=["project-graph.json","source-maps.json","file-map.json"] as const,files=(graph:unknown={nodes:{},dependencies:{}})=>[{name:"project-graph.json",value:graph},{name:"source-maps.json",value:{}},{name:"file-map.json",value:{fileMap:{projectFileMap:{},nonProjectFiles:[]}}}] as const;

test("actual Node graph publication refuses write faults before child dispatch and preserves prior files",async()=>withGraphPublicationTestRuntimeV1(original=>withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"cache:store-entry",0),(host,actualPhase)=>withGraphPublicationNodeV1(original,host,actualPhase,async run=>{expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);const database=new Database(":memory:");try{for(const row of fixture.faults)expect(database.query("SELECT ?1 AS code, 1 AS prior, 0 AS dispatch").get(row.originalCode)).toEqual({code:row.originalCode,prior:1,dispatch:0});}finally{database.close();}const result=await run("faults");expect(result.status,result.stderr).toBe(0);expect(result.signal).toBe(null);expect(JSON.parse(result.stdout.trim().split("\n").at(-1)!)).toEqual({faults:fixture.faults,rollbackCauseHeld:fixture.rollbackCauseHeld,rollbackBackupRetained:fixture.rollbackBackupRetained,generationRefused:fixture.generationRefused,interruptionRefused:fixture.interruptionRefused});}))),stretchedBudgetMillisecondsV1(120_000));

test("actual admitted graph writer keeps original producer custody through receipt minting",async()=>withGraphPublicationFixtureInvocationV1(original=>withNxGraphFixtureV1(repository.root,original,async(directory,environment,store,_track,operation)=>{
 const control=operation.effectControl,toolingIdentity=environment.SEMIO_NX_TOOLING_IDENTITY!,root=repository.root,started=Date.now()-1000,own=join(directory,"inference","p-"+process.pid),receiptNames=["emoji-project-json.publication.json","test-cases.publication.json"],publication={version:1,revision:toolingIdentity,pid:process.pid,startedAt:started,completedAt:Date.now(),inference:[{path:join(directory,"inference/header.json"),digest:toolingIdentity,authorityObservations:[],observations:[]}],observations:[]};await mkdir(own,{recursive:true});await writeFile(join(directory,"inference/header.json"),JSON.stringify({result:null}));for(const name of receiptNames){await writeFile(join(own,name),JSON.stringify(publication));await writeFile(join(directory,"inference",name),JSON.stringify({...publication,pid:process.pid+1}));}
 const boundary=Math.floor(publication.completedAt/1000)*1000+1000;while(Date.now()<boundary){await control.publish({resource:"nx:fixture-filesystem-time",mode:"shared",elapsedMs:0});await control.yieldContinuation();await delay(10,undefined,{signal:control.signal});}let callbackHeld=false,minted=false,forgedLeaseRefused=false,foreignControlRefused=false,expiredLeaseRefused=false;let held:GraphPublicationLeaseV1|undefined,ports:any;const hash=createHash("sha256").update("").digest("hex"),capture=async()=>({version:1,epoch:"actual-empty-fixture",sequence:0,globalIdentity:{paths:[],sha256:hash},selectedMembership:{paths:[],sha256:hash},changes:[]});
 await withGraphPublicationLeaseV1(repository.root,directory,toolingIdentity,control,lease=>publishGraphGenerationV1(store,lease,{directory,toolingIdentity,files:files(),environment,generationHolds:()=>true,published:async token=>{held=token;callbackHeld=token===lease;ports={control,publication:token,toolingIdentity,environment,generationHolds:()=>true,capture};const graphTime=Number((await lstat(join(directory,"project-graph.json"),{bigint:true})).mtimeNs)/1e6;expect(publication.completedAt).toBeLessThanOrEqual(graphTime);minted=await writeSelectedGraphPublisherReceiptV1(root,directory,started,ports);for(const kind of ["forged","foreign"])try{await writeSelectedGraphPublisherReceiptV1(root,directory,started,{...ports,...(kind==="forged"?{publication:{...token}}:{control:{...control}})});}catch(error){if(!String(error).includes("Original graph publication lease"))throw error;if(kind==="forged")forgedLeaseRefused=true;else foreignControlRefused=true;}}}));
 try{await writeSelectedGraphPublisherReceiptV1(root,directory,started,ports);}catch(error){if(!String(error).includes("Original graph publication lease"))throw error;expiredLeaseRefused=true;}let ownSymlinkRefused=false,wrongOwnPidRefused=false,missingOwnRefused=false;await withGraphPublicationLeaseV1(repository.root,directory,toolingIdentity,control,async token=>{ports={...ports,publication:token};await rename(own,own+".original");await symlink(own+".original",own,process.platform==="win32"?"junction":"dir");try{ownSymlinkRefused=!await writeSelectedGraphPublisherReceiptV1(root,directory,started,ports);}finally{await unlink(own);await rename(own+".original",own);}await writeFile(join(own,receiptNames[0]!),JSON.stringify({...publication,pid:process.pid+1}));wrongOwnPidRefused=!await writeSelectedGraphPublisherReceiptV1(root,directory,started,ports);await unlink(join(own,receiptNames[0]!));missingOwnRefused=!await writeSelectedGraphPublisherReceiptV1(root,directory,started,ports);});
 expect(held).toBeDefined();expect({callbackHeld,minted,leaseReleased:expiredLeaseRefused,expiredLeaseRefused,wrongOwnPidRefused,missingOwnRefused,ownSymlinkRefused,forgedLeaseRefused,foreignControlRefused}).toEqual(fixture.producerOwnership);
},"workspace")),stretchedBudgetMillisecondsV1(180_000));

test("actual admitted unchanged graph publication preserves accepted physical generation",async()=>withGraphPublicationFixtureInvocationV1(original=>withNxGraphFixtureV1(repository.root,original,async(directory,environment,store,_track,operation)=>{const control=operation.effectControl,toolingIdentity=environment.SEMIO_NX_TOOLING_IDENTITY!,publish=(graph?:unknown)=>withGraphPublicationLeaseV1(repository.root,directory,toolingIdentity,control,lease=>publishGraphGenerationV1(store,lease,{directory,toolingIdentity,files:files(graph),environment,generationHolds:()=>true})),snapshot=()=>Promise.all(names.map(async name=>{const file=join(directory,name),status=await lstat(file,{bigint:true});return[await readFile(file,"utf8"),String(status.ino),String(status.mtimeNs),String(status.ctimeNs)];}));await publish();const before=JSON.stringify(await snapshot()),receipt=join(directory,"semio-selected-graph-publisher.json");await writeFile(receipt,"original accepted producer");await publish();const preserved=JSON.stringify(await snapshot())===before;await publish({nodes:{leaf:{data:{root:"leaf"}}},dependencies:{leaf:[]}});expect({preserved,changedPublished:JSON.stringify(await snapshot())!==before,receiptPreserved:await readFile(receipt,"utf8")==="original accepted producer"}).toEqual(fixture.unchangedGeneration);},"workspace")),stretchedBudgetMillisecondsV1(180_000));



test("a live tree that moved after the snapshot never refuses or withholds graph publication",async()=>withGraphPublicationFixtureInvocationV1(original=>withNxGraphFixtureV1(repository.root,original,async(directory,environment,store,_track,operation)=>{
 expect(new Ajv({strict:true}).validate(staleSchema,staleFixture)).toBe(true);
 const control=operation.effectControl,toolingIdentity=environment.SEMIO_NX_TOOLING_IDENTITY!,sourceNames=Array.from({length:staleFixture.moved},(_,index)=>`${staleFixture.source}-${String(index).padStart(2,"0")}`),manifest=join(directory,"input-manifest.json"),hash=(value:string)=>createHash("sha256").update(value).digest("hex");
 await Promise.all(sourceNames.map(name=>writeFile(join(directory,name),staleFixture.changed)));
 const key=manifestWriteV1(manifest,{version:1,sources:"fixture",files:Object.fromEntries(sourceNames.map(name=>[name,hash(staleFixture.original)])),lockfiles:{},generated:"",toolchain:"fixture",flags:""});
 const movedEnvironment={...environment,...manifestEnvironmentV1(manifest,key),SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:directory},database=new Database(":memory:");
 let callbacks=0;const publish=(graph:unknown)=>withGraphPublicationLeaseV1(repository.root,directory,toolingIdentity,control,lease=>publishGraphGenerationV1(store,lease,{directory,toolingIdentity,files:files(graph),environment:movedEnvironment,generationHolds:()=>true,published:async()=>{callbacks++;}}));
 try{
  expect(retainManifestGateV1(movedEnvironment)!().changed).toHaveLength(staleFixture.moved);
  for(const mode of staleFixture.cases){
   const graph={nodes:{[mode]:{data:{root:mode}}},dependencies:{[mode]:[]}},oracle=database.query("select ?1 as callbacks").get(callbacks+1) as {callbacks:number};
   await publish(graph);
   expect(callbacks).toBe(oracle.callbacks);
   expect(JSON.parse(await readFile(join(directory,"project-graph.json"),"utf8"))).toEqual(graph);
   expect(existsSync(join(store.root,"manifests"))).toBe(false);
  }
 }finally{database.close();}
},"workspace")),stretchedBudgetMillisecondsV1(180_000));

test("graph publication rolls back when selected source custody fails before commit",async()=>withGraphPublicationFixtureInvocationV1(async original=>{
 const directory=await repository.scratch("publish-"),control=createIssuedResourceControlV1(original,"graph:selected-source-precommit",0),tooling="a".repeat(64);
 const {publishGraphTransactionV1,readGraphPublicationSnapshotV1}=await import("../📦️transaction/🟦️.ts"),before=files({nodes:{original:{data:{root:"original"}}},dependencies:{original:[]}}),after=files({nodes:{selected:{data:{root:"selected"}}},dependencies:{selected:[]}}),database=new Database(":memory:");
 try{await withGraphPublicationLeaseV1(repository.root,directory,tooling,control,async lease=>{await publishGraphTransactionV1(lease,before,()=>true);const priorFiles=await Promise.all(names.map(name=>readFile(join(directory,name))));let called=0;const guard=async()=>{called++;throw Error("selected source changed");};await expect(publishGraphTransactionV1(lease,after,()=>true,undefined,guard)).rejects.toThrow("selected source changed");expect(called).toBe(1);expect(await Promise.all(names.map(name=>readFile(join(directory,name))))).toEqual(priorFiles);const prior=JSON.parse(await readFile(join(directory,"project-graph.json"),"utf8")),oracle=database.query("select 'original' as owner").get() as {owner:string};expect(Object.keys(prior.nodes)).toEqual([oracle.owner]);expect(readGraphPublicationSnapshotV1(directory,names,lease)).toBeNull();});}finally{database.close();}
}),stretchedBudgetMillisecondsV1(60_000));
