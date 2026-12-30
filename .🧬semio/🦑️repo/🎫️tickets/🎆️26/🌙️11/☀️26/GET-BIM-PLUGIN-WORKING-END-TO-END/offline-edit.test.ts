import { expect, test } from "bun:test";
import vectors from "./offline-edit.vectors.json";
import { assertOneNewWall, offlineEditGate } from "./offline-edit.mjs";

test("one wall must survive without changing existing identities or properties",()=>{
 expect(()=>assertOneNewWall(vectors.before,vectors.after)).not.toThrow();
 expect(()=>assertOneNewWall(vectors.before,vectors.changed)).toThrow();
 expect(()=>assertOneNewWall(vectors.before,vectors.before)).toThrow();
});

test("outage gate requires a saved archive, reload identity, and always reconnects",async()=>{
 let online=true, calls:string[]=[];const saved={key:"doc",sha256:"a".repeat(64)};
 const ports={semantic:async(phase:string)=>phase==="before"?vectors.before:vectors.after,storage:async()=>[{key:"doc",sha256:"b".repeat(64)}],offline:async(value:boolean)=>{online=!value;calls.push(value?"offline":"online");},online:async()=>online,edit:async()=>{calls.push("edit");},waitSaved:async()=>saved,reload:async()=>{calls.push("reload");},verifySaved:async()=>{calls.push("verify");}};
 await offlineEditGate(ports);expect(calls).toEqual(["offline","edit","online","reload","verify"]);
 await expect(offlineEditGate({...ports,waitSaved:async()=>null})).rejects.toThrow();expect(online).toBe(true);
 await expect(offlineEditGate({...ports,waitSaved:async()=>({key:"doc",sha256:"b".repeat(64)})})).rejects.toThrow();expect(online).toBe(true);
 await expect(offlineEditGate({...ports,semantic:async(phase:string)=>phase==="reopened"?vectors.before:phase==="before"?vectors.before:vectors.after})).rejects.toThrow();
 await expect(offlineEditGate({...ports,edit:async()=>{throw Error("edit failed");}})).rejects.toThrow();expect(online).toBe(true);
});

test("the library-mode outage must advance the saved checkpoint revision", async () => {
  let online = true;
  const before = { key: "doc", sha256: "a".repeat(64), revision: 5 };
  const after = { key: "doc", sha256: "b".repeat(64), revision: 6 };
  const ports = {
    semantic: async (phase: string) => phase === "before" ? vectors.before : vectors.after,
    storage: async () => [before], offline: async (value: boolean) => { online = !value; },
    online: async () => online, edit: async () => {}, waitSaved: async () => after,
    reload: async () => {}, verifySaved: async () => {},
  };
  expect(await offlineEditGate(ports)).toEqual(after);
  await expect(offlineEditGate({ ...ports, waitSaved: async () => ({ ...after, revision: 4 }) })).rejects.toThrow("revision");
  await expect(offlineEditGate({ ...ports, waitSaved: async () => ({ key: after.key, sha256: after.sha256 }) })).rejects.toThrow("revision");
  expect(online).toBe(true);
});
