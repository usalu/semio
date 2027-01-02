import Ajv2020 from "ajv/dist/2020";
import evidence from "./fixture.json";
import schema from "./fixture.schema.json";
import { expect, test } from "bun:test";
import { observeRendererCheckpointV1 } from "./🟦️.ts";

const scope = { spaceId: "space", documentId: "document" };
function setup() {
 const authority = { userId: "user", expiresAt: Date.now()+60000, authorizationGeneration: 1, sessionBindingSha256: "d".repeat(64) };
 const entry = { scope, documentId: scope.documentId, clientInstanceId: "client", session: { instanceId: 7, app: {id: "app"} } };
 const identity = { scope, clientInstanceId: "client", activationGeneration: "1", verifiedSurfaceId: "app", windowKindId: "window" };
 const store = { getRevisionSnapshot: () => 3 };
 const actor = { ...identity, identity, sessionInstanceId: 7, windows: new Map([["window",store]]), queries: { query: async (owner: unknown) => ({owner, outcome:"answered", answer:JSON.stringify(evidence)}) } };
 const state: any = { entry, retained:actor, worker:{}, authority, identityUserId:"user", retired:false };
 return {state,actor};
}

test("observes only the current authenticated mounted checkpoint", async () => {
 expect(new Ajv2020({strict:true}).validate(schema,evidence)).toBe(true);
 const {state,actor}=setup();
 expect(await observeRendererCheckpointV1(scope,()=>state,new AbortController().signal)).toEqual(evidence);
 actor.queries.query = async (owner: any) => ({owner:{...owner,clientInstanceId:"other"},outcome:"answered",answer:JSON.stringify(evidence)});
 await expect(observeRendererCheckpointV1(scope,()=>state,new AbortController().signal)).rejects.toThrow("refused");
 actor.queries.query = async (owner: any) => ({owner,outcome:"answered",answer:JSON.stringify({...evidence,secret:"x"})});
 await expect(observeRendererCheckpointV1(scope,()=>state,new AbortController().signal)).rejects.toThrow("fields");
});

test("retirement and session replacement invalidate late worker replies", async () => {
 for (const change of ["retired","worker","authority"]) {
  const {state,actor}=setup(); let finish: (value:any)=>void = () => {}; let owner: any;
  actor.queries.query = (input:any) => {owner=input; return new Promise(resolve=>{finish=resolve;});};
  const pending=observeRendererCheckpointV1(scope,()=>state,new AbortController().signal);
  if(change==="retired")state.retired=true; else if(change==="worker")state.worker={}; else state.authority={...state.authority,authorizationGeneration:2};
  finish({owner,outcome:"answered",answer:JSON.stringify(evidence)});
  await expect(pending).rejects.toThrow("retired");
 }
});
