import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { callerRepositoryRootV1, callerOriginalRootV1, readNativeCallerAuthorityV1, requireNativeCallerCheckoutV1 } from "../../🟦️.ts";
import {ownedWorkspaceOfV1} from "../../🧊️frozen-origin/🟦️.ts";
import {resolve,join} from "node:path";
import {tmpdir} from "node:os";
import {randomUUID} from "node:crypto";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import fixture from "./🔣️.json";

/** 🧫️ Runs `body` as a process outside a snapshot lane: the lane's shared live lease store is hidden, so a private temporary workspace keeps its own lease partition instead of reaching the fenced live store of the checkout. */
async function withoutLaneV1<T>(body:()=>Promise<T>):Promise<T>{
  const key=MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment,saved=process.env[key];
  delete process.env[key];
  try{return await body();}finally{if(saved===undefined)delete process.env[key];else process.env[key]=saved;}
}

test("every admitted caller principal names its repository root and every other shape is refused, as an independent SQLite projection says", () => {
  const database = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const value = row.name.startsWith("workspace command") && row.value && "workspaceRoot" in row.value && row.value.workspaceRoot === "/repo" ? {...row.value,workspaceRoot:resolve("repo")} : row.value;
      const wire = JSON.stringify(value), oracle = database.query("select case when ?1 is null then null when json_type(?1,'$.version') is null and json_type(?1,'$.native') is null then json_extract(?1,'$.workspaceRoot') when json_type(?1,'$.native')='object' then json_extract(?1,'$.workspaceRoot') else json_extract(?1,'$.repositoryRoot') end root").get(wire) as { root: string | null };
      if (row.accepted) {
        expect(callerRepositoryRootV1(value), row.name).toBe(oracle.root!);
        expect(oracle.root, row.name).not.toBeNull();
      } else expect(() => callerRepositoryRootV1(row.value), row.name).toThrow("Original");
    }
  } finally { database.close(); }
});

test("workspace authority supplies only the repository root", () => {
  const caller = {workspaceRoot: resolve("repo")};
  expect(callerRepositoryRootV1(caller)).toBe(caller.workspaceRoot);
  expect(() => readNativeCallerAuthorityV1(caller)).toThrow("Original native caller capabilities required");
});

test("issued workspace caller can inspect its own partition and foreign workspaces remain refused", () => withoutLaneV1(async () => {
  const root=join(tmpdir(),"semio-clean-authority-"+randomUUID());
  const envelope=createScriptProcessEnvelope({version:1,owner:"workspace-root",maximumElapsedMilliseconds:10000},{workspaceRoot:root},Date.now());
  await withScriptProcessEnvelope(envelope,async invocation=>{
    const control=createIssuedResourceControlV1(invocation,"clean:dependency-preservations",10000);
    expect(ownedWorkspaceOfV1({root:callerRepositoryRootV1(invocation.capabilities),original:callerOriginalRootV1(invocation.capabilities)},root)).toBe(root);
    expect(ownedWorkspaceOfV1({root:callerRepositoryRootV1(invocation.capabilities),original:callerOriginalRootV1(invocation.capabilities)},resolve(root,"..","foreign"))).toBeUndefined();
  });
}));

test("an issued caller that runs in a command snapshot inspects the original workspace although the checking process carries no snapshot environment", () => withoutLaneV1(async () => {
  const root=join(tmpdir(),"semio-clean-authority-"+randomUUID()),frozen=root+"-lane",saved={marker:process.env.SEMIO_SOURCE_SNAPSHOT,receipt:process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT};
  delete process.env.SEMIO_SOURCE_SNAPSHOT;delete process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT;
  try{
    const envelope=createScriptProcessEnvelope({version:1,owner:"workspace-root",maximumElapsedMilliseconds:10000},{workspaceRoot:frozen,originalRoot:root},Date.now());
    await withScriptProcessEnvelope(envelope,async invocation=>{
      const control=createIssuedResourceControlV1(invocation,"clean:snapshot-caller",10000);
      expect(callerRepositoryRootV1(invocation.capabilities)).toBe(frozen);
      expect(callerOriginalRootV1(invocation.capabilities)).toBe(root);
      const authority={root:callerRepositoryRootV1(invocation.capabilities),original:callerOriginalRootV1(invocation.capabilities)};
      expect(ownedWorkspaceOfV1(authority,root)).toBe(root);
      expect(ownedWorkspaceOfV1(authority,join(frozen,"a"))).toBe(root);
      expect(ownedWorkspaceOfV1({root:callerRepositoryRootV1(invocation.capabilities),original:callerOriginalRootV1(invocation.capabilities)},resolve(root,"..","foreign"))).toBeUndefined();
    });
  }finally{for(const[key,value]of[["SEMIO_SOURCE_SNAPSHOT",saved.marker],["SEMIO_SOURCE_SNAPSHOT_RECEIPT",saved.receipt]]as const){if(value===undefined)delete process.env[key];else process.env[key]=value;}}
}));

test("a snapshot-lane caller is accepted for its frozen copy and for the issued original checkout, and refused for a foreign checkout, as the authorizer compile requires",()=>{
  const live=join(tmpdir(),"semio-lane-live-"+randomUUID()),frozen=live+"-frozen",foreign=live+"-foreign",saved={marker:process.env.SEMIO_SOURCE_SNAPSHOT,receipt:process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT};
  delete process.env.SEMIO_SOURCE_SNAPSHOT;delete process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT;
  try{
    const original={workspaceRoot:frozen,originalRoot:live},authority={original,repositoryRoot:frozen,originalRoot:live} as unknown as Parameters<typeof requireNativeCallerCheckoutV1>[0],key="orchestration.caller-repository-root-refused";
    expect(()=>requireNativeCallerCheckoutV1(authority,live,key)).not.toThrow();
    expect(()=>requireNativeCallerCheckoutV1(authority,frozen,key)).not.toThrow();
    expect(()=>requireNativeCallerCheckoutV1(authority,foreign,key)).toThrow();
  }finally{for(const[key,value]of[["SEMIO_SOURCE_SNAPSHOT",saved.marker],["SEMIO_SOURCE_SNAPSHOT_RECEIPT",saved.receipt]]as const){if(value===undefined)delete process.env[key];else process.env[key]=value;}}
});
