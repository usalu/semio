import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { launchEnvironment, ownedListener } from "./🔍️mounted-launch-policy.mjs";

test("listener ancestry agrees with SQLite recursive ownership oracle", () => {
  const db = new Database(":memory:");
  db.run("create table process(pid integer, parent integer)");
  for (const [pid,parent] of [[10,1],[11,10],[12,11],[20,1]]) db.run("insert into process values (?,?)",[pid,parent]);
  const oracle = db.query("with recursive tree(pid) as (select 10 union all select process.pid from process join tree on process.parent=tree.pid) select pid from tree").all().map(row => row.pid);
  for (const pid of [10,11,12,20]) {
    const chain = pid === 12 ? [{pid:12},{pid:11},{pid:10}] : pid === 11 ? [{pid:11},{pid:10}] : [{pid}];
    const args = [[pid],chain,{pid:10,startMs:1000},{pid:10,startMs:1000},{pid,startMs:1100},1000];
    if (oracle.includes(pid)) expect(ownedListener(...args)).toBe(pid);
    else expect(() => ownedListener(...args)).toThrow();
  }
  expect(() => ownedListener([11,12],[{pid:10}],{pid:10,startMs:1000},{pid:10,startMs:1000},{pid:11,startMs:1100},1000)).toThrow();
  expect(() => ownedListener([11],[{pid:10}],{pid:10,startMs:1000},{pid:10,startMs:2000},{pid:11,startMs:1100},1000)).toThrow();
  expect(() => ownedListener([11],[{pid:10}],{pid:10,startMs:3000},{pid:10,startMs:3000},{pid:11,startMs:1000},3000)).toThrow();
  db.close();
});

test("environment discards diagnostic selectors but retains managed admission", () => {
  expect(launchEnvironment({SEMIO_PROBE_URL:"override",SEMIO_PLUGIN_CATALOG:"override",SEMIO_DEV_SERVE_INSTANCE_ROOT:"override",SEMIO_PLAYGROUND_SESSION_OUTPUT_ROOT:"override",SEMIO_RUNTIME_DIAGNOSTICS:"1",SEMIO_WORKSPACE_ROOT_PATH:"override",SEMIO_WGPU_COMPOSITION_PATH:"override",S_OS_PORT:"42",S_DATA_DIR:"override",S_HUB_URL:"override",S_LOCAL_ONLY:"0",SEMIO_AGENT_SESSION:"address",PATH:"path"})).toEqual({SEMIO_AGENT_SESSION:"address",PATH:"path"});
});
