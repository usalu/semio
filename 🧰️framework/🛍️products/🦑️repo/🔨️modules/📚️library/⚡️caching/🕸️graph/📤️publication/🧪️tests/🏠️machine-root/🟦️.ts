import{expect,test}from"bun:test";
import{resolve}from"node:path";
import{graphPublicationRootsV1,graphPublicationWithWorkspaceRootV1}from"../../🟦️.ts";

const publication=(environment:Record<string,string|undefined>)=>({directory:"/d",toolingIdentity:"0".repeat(64),files:[],environment,generationHolds:()=>true}) as never;

/** 🏠️ Contract: a publication from a snapshot lane reads its sources from the snapshot and its machine state from the live root; a live caller has one root for both. */
test("a snapshot publication caller splits source and machine roots, a live caller has one",()=>{
 const snapshot=resolve("/tmp/semio-snapshot-lane/source-1"),live=resolve("/tmp/semio-live-root");
 expect(graphPublicationRootsV1({workspaceRoot:snapshot,originalRoot:live})).toEqual({source:snapshot,machine:live});
 expect(graphPublicationRootsV1({workspaceRoot:live})).toEqual({source:live,machine:live});
 expect(graphPublicationRootsV1({workspaceRoot:live,originalRoot:live})).toEqual({source:live,machine:live});
});

/** 🏠️ Contract: the workspace a bare forwarded publication is named after is the machine root, the one its funded namespace and native directory are compared against. */
test("a bare forwarded publication from a snapshot lane is named after the live machine root",()=>{
 const snapshot=resolve("/tmp/semio-snapshot-lane/source-1"),live=resolve("/tmp/semio-live-root"),roots=graphPublicationRootsV1({workspaceRoot:snapshot,originalRoot:live});
 const filled=graphPublicationWithWorkspaceRootV1(publication({SEMIO_NX_GRAPH_STORAGE:"/s"}),roots.machine) as unknown as{environment:Record<string,string>};
 expect(filled.environment.NX_WORKSPACE_ROOT_PATH).toBe(live);
 const named=publication({NX_WORKSPACE_ROOT_PATH:live});expect(graphPublicationWithWorkspaceRootV1(named,roots.machine)).toBe(named);
});
