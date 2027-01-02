import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
const d=join(import.meta.dirname,"🗑️generated/bim-worker-replacement-cutover-stage"),r=JSON.parse(readFileSync(join(d,"review.json"),"utf8")),source=readFileSync(join(d,r.changes[0].after),"utf8");
const {swapReplacementOwnersV1}=await import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(source)).toString("base64"));
const rows=JSON.parse(readFileSync(join(import.meta.dirname,"bim-worker-replacement-cutover-vectors.json"),"utf8"));
for(const row of rows)test(row.name,()=>{
 const prior={owner:"typescript",clientInstanceId:"old"},candidate={owner:"typescript",clientInstanceId:"new"},oldState={runtimeKey:"key",openClientInstanceId:"old",closed:false},newState={runtimeKey:"key",openClientInstanceId:"new",closed:false};
 const owners=new Map([["key",row.ownerMatches?prior:{...prior}]]),states=new Map([["key",row.stateMatches?oldState:{...oldState}]]);
 if(row.candidateClosed)newState.closed=true;
 const token=swapReplacementOwnersV1(owners,states,"key",prior,oldState,candidate,newState);
 const db=new Database(":memory:");try{const expected=db.query("SELECT ?1 AND ?2 AND NOT ?3 AS valid").get(Number(row.ownerMatches),Number(row.stateMatches),Number(row.candidateClosed)) as {valid:number};expect(Boolean(token)).toBe(Boolean(expected.valid));expect(Boolean(token)).toBe(row.installed)}finally{db.close()}
 if(token){expect(owners.get("key")).toBe(candidate);expect(states.get("key")).toBe(newState);expect(token.rollback()).toBe(true);expect(owners.get("key")).toBe(prior);expect(states.get("key")).toBe(oldState);expect(token.rollback()).toBe(false)}
});
test("rollback never overwrites a newer owner",()=>{
 const prior={owner:"typescript",clientInstanceId:"old"},candidate={owner:"typescript",clientInstanceId:"new"},oldState={runtimeKey:"key",openClientInstanceId:"old",closed:false},newState={runtimeKey:"key",openClientInstanceId:"new",closed:false},owners=new Map([["key",prior]]),states=new Map([["key",oldState]]);
 const token=swapReplacementOwnersV1(owners,states,"key",prior,oldState,candidate,newState)!;const later={owner:"typescript",clientInstanceId:"later"};owners.set("key",later);
 expect(token.rollback()).toBe(false);expect(owners.get("key")).toBe(later);expect(states.get("key")).toBe(newState);
});

test("cutover does not invoke overridden instance map methods",()=>{
 const prior={owner:"typescript",clientInstanceId:"old"},candidate={owner:"typescript",clientInstanceId:"new"},oldState={runtimeKey:"key",openClientInstanceId:"old",closed:false},newState={runtimeKey:"key",openClientInstanceId:"new",closed:false},owners=new Map([["key",prior]]),states=new Map([["key",oldState]]);
 owners.set=()=>{throw Error("reentrant set")};states.get=()=>{throw Error("reentrant get")};
 const token=swapReplacementOwnersV1(owners,states,"key",prior,oldState,candidate,newState);expect(token).toBeDefined();expect(token!.rollback()).toBe(true);expect(Map.prototype.get.call(owners,"key")).toBe(prior);expect(Map.prototype.get.call(states,"key")).toBe(oldState);
});

test("rollback never reinstalls a retired predecessor",()=>{
 const prior={owner:"typescript",clientInstanceId:"old"},candidate={owner:"typescript",clientInstanceId:"new"},oldState={runtimeKey:"key",openClientInstanceId:"old",closed:false},newState={runtimeKey:"key",openClientInstanceId:"new",closed:false},owners=new Map([["key",prior]]),states=new Map([["key",oldState]]);
 const token=swapReplacementOwnersV1(owners,states,"key",prior,oldState,candidate,newState)!;oldState.closed=true;expect(token.rollback()).toBe(false);expect(owners.get("key")).toBe(candidate);expect(states.get("key")).toBe(newState);
});

test("sealing only confirms the exact live tentative successor and is one-shot",()=>{
 const prior={owner:"typescript",clientInstanceId:"old"},candidate={owner:"typescript",clientInstanceId:"new"},oldState={runtimeKey:"key",openClientInstanceId:"old",closed:false},newState={runtimeKey:"key",openClientInstanceId:"new",closed:false},owners=new Map([["key",prior]]),states=new Map([["key",oldState]]);
 const token=swapReplacementOwnersV1(owners,states,"key",prior,oldState,candidate,newState)!;expect(token.seal()).toBe(true);expect(token.seal()).toBe(false);expect(token.rollback()).toBe(false);
});
test("sealing refuses a closed tentative candidate",()=>{
 const prior={owner:"typescript",clientInstanceId:"old"},candidate={owner:"typescript",clientInstanceId:"new"},oldState={runtimeKey:"key",openClientInstanceId:"old",closed:false},newState={runtimeKey:"key",openClientInstanceId:"new",closed:false},owners=new Map([["key",prior]]),states=new Map([["key",oldState]]);
 const token=swapReplacementOwnersV1(owners,states,"key",prior,oldState,candidate,newState)!;newState.closed=true;expect(token.seal()).toBe(false);expect(token.rollback()).toBe(false);
});
