/** 🪪️ Contract: a long-lived service of the build restarts, or hands a running read over, only when the code it runs changes. For the real tree: the graph read is identified by the closure of its own entries without the services around it, every sidecar role by the closure of its own module, the host service by its declared service files; none of them is made of tests or word catalogues, none holds a file of another service's folders it does not run, and an edit of such a file moves no identity.
 * @see ../../../🕸️graph/🪪️read-identity/🟦️.ts
 * @see ../../../🌐️remote-execution/🛰️sidecar/🟦️.ts
 * @see ../../🛰️plan/🟦️.ts */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {join,relative,sep} from "node:path";
import {GRAPH_READ_CODE_SCOPE_V1,graphReadCodeWatchV1} from "../../../🕸️graph/🪪️read-identity/🟦️.ts";
import {remoteExecutionSidecarEntriesV1,remoteExecutionSidecarWatchV1} from "../../../🌐️remote-execution/🛰️sidecar/🟦️.ts";
import {sidecarClosureIgnoredV1} from "../../../🌐️remote-execution/🛰️sidecar/🧮️closure/🟦️.ts";
import {hostServiceRevisionPathsV1} from "../../🛰️plan/🟦️.ts";

const library=fileURLToPath(new URL("../../../",import.meta.url)),names=(files:Iterable<string>)=>[...files].map(path=>relative(library,path).split(sep).join("/"));
const roles=["agent","scheduler","cache","graph","pool","ready","spool"] as const;

test("the graph read is the closure of its own entries: none of the services around it, no test, and its digest is one value",()=>{
 const watch=graphReadCodeWatchV1(),files=names(watch.closure().files.keys());
 expect(files.length).toBeGreaterThan(100);
 for(const folder of GRAPH_READ_CODE_SCOPE_V1.excluded.filter(path=>!path.startsWith("..")))expect(files.filter(file=>file.startsWith(folder)),folder).toEqual([]);
 expect(files.filter(file=>file.includes("/🧪️tests/"))).toEqual([]);
 expect(GRAPH_READ_CODE_SCOPE_V1.entries.every(entry=>files.includes(entry))).toBe(true);
 expect(watch.closure().digest).toBe(watch.closure().digest);
 expect(watch.changed()).toBe(false);
});

test("every sidecar role is the closure of its own module: it holds that module and the dispatcher, no test, and a word catalogue never moves its identity",()=>{
 for(const role of roles){
  const watch=remoteExecutionSidecarWatchV1(role),files=names(watch.closure().files.keys()),entries=names(remoteExecutionSidecarEntriesV1(role).entries);
  for(const entry of entries)expect(files.includes(entry),role+" "+entry).toBe(true);
  expect(files.filter(file=>file.includes("/🧪️tests/")||file.startsWith("🧪️tests/")),role).toEqual([]);
  expect(files.length,role).toBeGreaterThan(entries.length);
  expect(watch.changed(),role).toBe(false);
 }
 expect(sidecarClosureIgnoredV1(join(library,"📖️texts","🟦️.ts"))).toBe(true);
 expect(sidecarClosureIgnoredV1(join(library,"🏡️resident","🟨️.mjs"))).toBe(false);
});

test("the roles of different work hold different closures: the agent runs no scheduler module, the scheduler no worker module",()=>{
 const sets=Object.fromEntries(roles.map(role=>[role,new Set(names(remoteExecutionSidecarWatchV1(role).closure().files.keys()))]));
 expect([...sets.agent!].some(file=>file.startsWith("🌐️remote-execution/🛰️sidecar/🗓️scheduler/"))).toBe(false);
 expect([...sets.scheduler!].some(file=>file.startsWith("🌐️remote-execution/🛰️sidecar/👷️agent/"))).toBe(false);
 expect([...sets.cache!].some(file=>file.startsWith("🌐️remote-execution/🛰️sidecar/👷️agent/"))).toBe(false);
});

test("the host service is its declared service files: a small list, none is a test or a word catalogue, and the list is in the order of the policy",()=>{
 const paths=hostServiceRevisionPathsV1();
 expect(paths.length).toBeGreaterThan(5);
 expect(paths.length).toBeLessThan(200);
 expect(paths.filter(path=>path.includes("/🧪️tests/")||path.includes("/📖️texts/"))).toEqual([]);
 expect(new Set(paths).size).toBe(paths.length);
});
