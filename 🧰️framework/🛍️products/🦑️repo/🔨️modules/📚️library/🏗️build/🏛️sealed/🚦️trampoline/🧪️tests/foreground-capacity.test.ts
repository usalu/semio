import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { repositoryCommandKernelKeyV1, repositoryCommandKernelV1 } from "../../../⌨️command/🧭️selection/🟦️.ts";
import { readSealedPointerV1, sealedEntryOfV1, writeSealedCheckedV1 } from "../../🟦️.ts";
import { fixtureEntryV1, makeFixtureWorkspaceV1, testPolicyV1 } from "../../🧪️tests/🧫️fixtures/🟦️.ts";
import { startImplementationV1, startVerdictV1 } from "../🟦️.ts";
import exactSourceCases from "../../🧪️tests/exact-source.json" with { type: "json" };
import cases from "./foreground-capacity.json" with { type: "json" };
import type { NxAuthorizerReadSessionV1 } from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";

test.each(cases)("foreground $startup capture requires capacity $admission", async row => {
  using database = new Database(":memory:");
  const oracle = database.query<{ captures: string }, [string, string]>(
    "SELECT CASE WHEN ?2 <> 'grant' THEN json_array() WHEN ?1 = 'no-pointer' THEN json_array('door') ELSE json_array('kernel') END AS captures",
  );
  expect(JSON.parse(oracle.get(row.startup, row.admission)!.captures)).toEqual(row.captures);

  const root = makeFixtureWorkspaceV1();
  const priorExit = process.exitCode ?? 0;
  const policy = { ...testPolicyV1, promotion: { ...testPolicyV1.promotion, rule: "explicit" as const } };
  const environment = { [policy.modeVariable]: "sealed", SEMIO_LANGUAGE: "en" };
  const argv = ["repo", "--help"];
  const hasDoor = row.startup === "missing-kernel";
  const door = hasDoor
    ? repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../🚪️entry/🟦️.ts", import.meta.url)))
    : fixtureEntryV1;
  const kernel = repositoryCommandKernelKeyV1(repositoryCommandKernelV1(argv.slice(1), environment).entry);
  const digest = "a".repeat(64);
  const grants = new Set<string>();
  const sessions = new Map<string, { files: { readonly size: number } }>();
  const releasedSources: number[] = [];
  const captured: { entry: string; grant: string | undefined; marker: string | undefined; held: boolean }[] = [];
  let requests = 0;
  try {
    if (hasDoor) {
      const store = sealedEntryOfV1(root, door, policy);
      mkdirSync(store.directory, { recursive: true });
      writeFileSync(store.pointer, JSON.stringify({
        version: 1, entry: door, digest, loader: "b".repeat(64), bytes: 1, files: 1,
        promotedAtMs: Date.now(), previous: [],
      }));
      writeSealedCheckedV1(store, { version: 1, entry: door, digest, atMs: Date.now(), drifted: false, refreshedAtMs: null });
      expect(readSealedPointerV1(store)?.digest).toBe(digest);
      expect(readSealedPointerV1(sealedEntryOfV1(root, kernel, policy))).toBeUndefined();
    }

    await startImplementationV1(root, argv, environment, {
      ...(hasDoor ? {} : { entry: door }),
      policy,
      refresh: () => undefined,
      promotionCapacity: async (incoming, _write, signal, work) => {
        const grant = `fixture-foreground-${++requests}`;
        if (row.admission === "refuse") throw new Error("fixture capacity refused");
        if (row.admission === "cancel") {
          process.emit("SIGINT");
          signal?.throwIfAborted();
        }
        grants.add(grant);
        try {
          return await work({ ...incoming, SEMIO_HOST_CAPACITY_GRANT: grant, SEMIO_FIXTURE_CAPTURE_ENV: "admitted" }, new AbortController().signal);
        } finally {
          releasedSources.push(sessions.get(grant)?.files.size ?? -1);
          grants.delete(grant);
        }
      },
      promote: async (_root, entry, admitted, _write, _stage, generation) => {
        const grant = admitted.SEMIO_HOST_CAPACITY_GRANT;
        const held = grant !== undefined && grants.has(grant);
        if (grant && generation) {
          sessions.set(grant, generation);
          generation.files.set("fixture", Promise.resolve(new Uint8Array(8)));
        }
        await Promise.resolve();
        captured.push({ entry, grant, marker: admitted.SEMIO_FIXTURE_CAPTURE_ENV, held: held && grants.has(grant!) });
        return { status: "blocked", pointer: { digest } };
      },
    });

    expect(requests).toBeGreaterThan(0);
    if (row.admission === "cancel") {
      expect(requests).toBe(1);
      expect(process.exitCode).toBe(130);
    }
    expect(grants.size).toBe(0);
    expect(releasedSources).toEqual(row.captures.map(() => 0));
    expect(captured.map(item => item.entry === door ? "door" : item.entry === kernel ? "kernel" : item.entry))
      .toEqual(row.captures);
    for (const item of captured) {
      expect(item.held).toBe(true);
      expect(item.grant).toMatch(/^fixture-foreground-\d+$/u);
      expect(item.marker).toBe("admitted");
    }
  } finally {
    process.exitCode = priorExit;
    rmSync(root, { recursive: true, force: true });
  }
});

test("each retained grant covers its shared foreground generation until every capture finishes",async()=>{
 const root=makeFixtureWorkspaceV1(),prior=process.exitCode??0,seen:unknown[]=[],released:number[]=[];let grants=0,held=false,active=0,peak=0,generation:NxAuthorizerReadSessionV1|undefined;const sizeOf=()=>generation===undefined?-1:generation.files.size+generation.listings.size+generation.kinds.size;
 try{
  await startImplementationV1(root,["repo","--help"],{SEMIO_REPO_SEAL:"sealed"},{policy:testPolicyV1,promotionCapacity:async(environment,_write,_signal,work)=>{grants++;generation=undefined;held=true;try{return await work({...environment,SEMIO_HOST_CAPACITY_GRANT:"fixture"},new AbortController().signal);}finally{released.push(sizeOf());held=false;}},promote:async(_root,entry,environment,_write,_stage,read)=>{expect(held).toBe(true);expect(environment.SEMIO_HOST_CAPACITY_GRANT).toBe("fixture");if(generation)expect(read).toBe(generation);else generation=read;read!.files.set(entry,Promise.resolve(new Uint8Array(8)));read!.listings.set(entry,{absent:true});read!.kinds.set(entry,"absent");seen.push(entry);active++;peak=Math.max(peak,active);await Promise.resolve();active--;return{status:"blocked",pointer:{digest:"a".repeat(64)}};}});
  expect(seen.length).toBeGreaterThan(1);expect(grants).toBeGreaterThan(0);expect(peak).toBe(1);expect(released).toEqual(Array(grants).fill(0));expect(held).toBe(false);
 }finally{process.exitCode=prior;rmSync(root,{recursive:true,force:true});}
});

test("verified promotion refuses before capture when its aggregate admission fails",async()=>{
 const root=makeFixtureWorkspaceV1(),prior=process.exitCode??0;let captures=0,requests=0;
 try{await startImplementationV1(root,["repo","capacity","status"],{SEMIO_REPO_SEAL:"promote"},{entry:"door",promotionCapacity:async()=>{requests++;throw Error("denied");},promote:async()=>{captures++;return{status:"blocked",pointer:{digest:"a".repeat(64)}};}});expect(requests).toBe(1);expect(captures).toBe(0);expect(process.exitCode).toBe(1);}
 finally{process.exitCode=prior;rmSync(root,{recursive:true,force:true});}
});

for(const mode of ["sealed","promote"] as const)test(`${mode} capture receives cancellation while its reservation stays held`,async()=>{
 const root=makeFixtureWorkspaceV1(),prior=process.exitCode??0,controller=new AbortController();let held=false,received:AbortSignal|undefined,started!:()=>void,resume!:()=>void;
 const entered=new Promise<void>(done=>{started=done;}),finish=new Promise<void>(done=>{resume=done;});
 try{
  const task=startImplementationV1(root,["repo","capacity","status"],{SEMIO_REPO_SEAL:mode},{entry:"door",promotionCapacity:async(environment,_write,_signal,work)=>{held=true;try{return await work({...environment,SEMIO_HOST_CAPACITY_GRANT:"fixture"},controller.signal);}finally{held=false;}},promote:async(_root,_entry,_environment,_write,_stage,_generation,demand)=>{received=demand?.signal;started();await finish;expect(held).toBe(true);received!.throwIfAborted();return{status:"blocked",pointer:{digest:"a".repeat(64)}};}});
  await entered;expect(received).toBe(controller.signal);controller.abort();expect(received?.aborted).toBe(true);expect(held).toBe(true);resume();await task;expect(held).toBe(false);
 }finally{resume?.();process.exitCode=prior;rmSync(root,{recursive:true,force:true});}
});

test("a foreground freshness check and a renewal ask for phased capacity and hand its due hook to every promotion while a promotion that runs a suite reserves up front",async()=>{
 const prior=process.exitCode??0;
 for(const[mode,argv,phasedRun] of [["sealed",["repo","capacity","status"],true],["promote",["repo","test-file"],true],["promote",["repo","test-file","some.test.ts"],false]] as const){
  const root=makeFixtureWorkspaceV1(),phases:(boolean|undefined)[]=[],hooks:(unknown)[]=[],due=async()=>undefined;
  try{
   await startImplementationV1(root,argv,{SEMIO_REPO_SEAL:mode},{entry:"door",promotionCapacity:async(environment,_write,_signal,work,ports)=>{phases.push(ports?.phased);return work({...environment,SEMIO_HOST_CAPACITY_GRANT:"fixture"},new AbortController().signal,due);},promote:async(_root,_entry,_environment,_write,_stage,_generation,demand)=>{hooks.push(demand?.due);return{status:"blocked",pointer:{digest:"a".repeat(64)}};}});
   if(phasedRun){expect(phases.length).toBeGreaterThan(0);expect(phases.every(phased=>phased===true)).toBe(true);expect(hooks.length).toBeGreaterThan(0);expect(hooks.every(hook=>hook===due)).toBe(true);}
   else{expect(phases).toEqual([false]);expect(hooks.every(hook=>hook===undefined)).toBe(true);}
  }finally{process.exitCode=prior;rmSync(root,{recursive:true,force:true});}
 }
});


test("current-source verdict reuses old exact content and rejects actual drift",()=>{
  using db=new Database(":memory:");
  for(const row of exactSourceCases.filter(row=>row.name==="earlier capture of unchanged source"||row.name==="earlier capture with drift")){
    const root=makeFixtureWorkspaceV1(),policy={...testPolicyV1,stampedFiles:[]},entry=fixtureEntryV1,digest="a".repeat(64),loader="b".repeat(64),store=sealedEntryOfV1(root,entry,policy);
    const content='export const v="A";',sha=createHash("sha256").update(content).digest("hex"),pointer={version:1 as const,entry,digest,loader,bytes:1,files:1,promotedAtMs:12,previous:[]};
    try{
      mkdirSync(store.directory,{recursive:true});
      writeFileSync(store.receipt(digest),JSON.stringify({version:2,entry,digest,loader,createdAtMs:12,capturedAtMs:row.captured,exactSource:true,changes:{previous:null,added:0,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree:{files:[["tool/helper.ts",sha,"0:0"]],directories:[],listings:[],absent:[]}}));
      if(row.tree==="stale")writeFileSync(join(root,"tool/helper.ts"),'export const v="B";');
      const oracle=db.query("SELECT CASE WHEN ?1 = 'fresh' THEN 'run' ELSE 'promote' END AS action").get(row.tree) as {action:string};
      expect(startVerdictV1(root,store,"sealed",pointer,false,policy,false,{},100).action,row.name).toBe(oracle.action);
      expect(oracle.action==="run",row.name).toBe(row.adopt);
    }finally{rmSync(root,{recursive:true,force:true});}
  }
});
