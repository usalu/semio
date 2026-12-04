import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import schema from "./required-boot-policy.json" with { type: "json" };

const churn = await import(resolve("🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts"));
type Kind = "prepared" | "stale" | "incomplete" | "unattested" | "unstaged";
type Verdicts = Readonly<Record<string, Kind>>;

const { requiredBootDecisionV1: decide, requiredStaleActivationV1: issue, retryRequiredActivationV1: retry } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔁️host-stale/🟦️.ts"));
function verdicts(rows: Verdicts) { return Object.entries(rows).map(([pluginId, kind]) => ({ pluginId, kind })); }

test("required verdict contract agrees with SQLite independent relational query", () => {
  const db = new Database(":memory:");
  try {
    db.run("create table required(id text primary key, position integer); create table verdict(id text primary key, kind text)");
    const oracle = db.query(`select case when exists(select 1 from required r left join verdict v on v.id=r.id where v.kind is null or v.kind not in ('prepared','stale')) then 'refuse' when exists(select 1 from required r join verdict v on v.id=r.id where v.kind='stale') then 'retry' else 'ready' end action`);
    const stale = db.query("select r.id from required r join verdict v on v.id=r.id where v.kind='stale' order by r.position");
    schema.required.forEach((id, i) => db.run("insert into required values (?,?)", [id, i]));
    for (const row of schema.cases) {
      db.run("delete from verdict");
      for (const [id, kind] of Object.entries(row.verdicts)) db.run("insert into verdict values (?,?)", [id, kind]);
      const result = decide(new Set(schema.required), verdicts(row.verdicts as Verdicts));
      expect(result.action).toBe(row.expected);
      expect(result.stale).toEqual(row.stale);
      expect(result.action).toBe((oracle.get() as {action:string}).action);
      expect(result.stale).toEqual((stale.all() as {id:string}[]).map(row => row.id));
    }
  } finally { db.close(); }
});

test("retries required stale only, bounded, and respects cancellation and refresh failure", async () => {
  const required = new Set(schema.required), foreign = new Set(schema.required);
  expect(issue(required, {pluginId:"optional", kind:"stale"}, "/fixture")).toBeUndefined();
  expect(issue(required, {pluginId:"beams", kind:"incomplete"}, "/fixture")).toBeUndefined();
  let attempts = 0, refreshes = 0;
  await expect(retry(required, async () => { attempts++; throw issue(required, {pluginId:"beams", kind:"stale"}, "/fixture"); }, async () => { refreshes++; }, {sleep:async()=>{},onRetry:()=>{}})).rejects.toThrow();
  expect(attempts).toBe(churn.churnProtocolV1().profiles.build.maximumAttempts);
  expect(refreshes).toBe(attempts - 1);
  const error = issue(foreign, {pluginId:"beams", kind:"stale"}, "/fixture");
  refreshes = 0;
  await expect(retry(required, async () => { throw error; }, async () => { refreshes++; }, {sleep:async()=>{},onRetry:()=>{}})).rejects.toBe(error);
  expect(refreshes).toBe(0);
  const cancelled = new AbortController(), reason = Error("cancelled");
  cancelled.abort(reason);
  await expect(retry(required, async () => 1, async () => {}, {signal:cancelled.signal})).rejects.toBe(reason);
  const failure = issue(required, {pluginId:"beams", kind:"stale"}, "/fixture");
  refreshes = 0;
  await expect(retry(required, async () => { throw failure; }, async () => { refreshes++; throw failure; }, {sleep:async()=>{},onRetry:()=>{}})).rejects.toBe(failure);
  expect(refreshes).toBe(1);
});

test("mutation at activation is retried and all required rows precede serving", async () => {
  const { requireBootVerdictsV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔁️host-stale/🟦️.ts"));
  const { playgroundActivationRequiredV1, playgroundComponentPassesV1 } = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧮️passes/🟦️.ts"));
  const required = new Set(schema.required), state = Object.fromEntries(schema.required.map(id => [id, "prepared"])) as Record<string, Kind>;
  const events:string[] = []; let attempt = 0;
  const check = () => requireBootVerdictsV1(required, verdicts({...state, optional:"stale"}), id => `/fixture/${id}`);
  await retry(required, async () => {
    attempt++; check();
    if (attempt === 1) state.beams = "stale";
    check();
    const receipt = {variant:"sourcing", profile:"prototype", plugins:[...required].map(pluginId => ({pluginId}))};
    expect(playgroundActivationRequiredV1("sourcing", "prototype", required, receipt)).toBe(false);
    expect(playgroundActivationRequiredV1("sourcing", "prototype", required, {...receipt, plugins:receipt.plugins.slice(1)})).toBe(true);
    events.push("serve");
  }, async () => {
    const selected = new Set(decide(required, verdicts(state)).stale);
    for (const pass of playgroundComponentPassesV1(schema.required[0]!, selected, false, "per-component")) for (const id of pass.selected) { events.push(id); state[id] = "prepared"; }
  }, {sleep:async()=>{},onRetry:()=>{}});
  expect(events).toEqual(["beams", "serve"]);
  expect(() => requireBootVerdictsV1(required, verdicts({beams:"stale"}), id => id)).toThrow("unavailable");
});

test("required verdicts stay strict under stale serve policy", async () => {
  const { preparedComponentVerdict } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts"));
  const facts = {pluginId:"beams",directoryPresent:true,descriptorPluginId:"beams",bridgePresent:true,artifactMarkerPresent:true,sourceVerdict:{kind:"stale",changedCount:1,changed:[{path:"fixture"}]}} as Parameters<typeof preparedComponentVerdict>[0];
  expect(preparedComponentVerdict(facts, {}).kind).toBe("stale");
  expect(preparedComponentVerdict(facts, {SEMIO_DEV_STALE_COMPONENT_POLICY:"serve"}).kind).toBe("prepared");
});

test("duplicate required identities fail closed", async () => {
  const { requireBootVerdictsV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔁️host-stale/🟦️.ts"));
  const required = new Set(["beams"]), rows = [{pluginId:"beams",kind:"prepared"},{pluginId:"beams",kind:"stale"}];
  expect(decide(required, rows).action).toBe("refuse");
  expect(() => requireBootVerdictsV1(required, rows, id => id)).toThrow("unavailable");
});

test("production wiring guards activation verdicts and the serving receipt", async () => {
  const { readFileSync } = await import("node:fs");
  const activation = readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🏃️execution/🟦️.ts"), "utf8");
  const root = readFileSync(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts"), "utf8");
  expect(activation.indexOf("requireBootVerdictsV1(required, verdicts")).toBeLessThan(activation.indexOf("await collectActivationArtifactsV1"));
  expect(activation).toContain("required?.has(plugin.pluginId) ? {} : process.env");
  expect(root).toContain("stagedComponentFacts(modules, id, workspace)");
  expect(root).toContain("runWithRequired(lane, required)");
  expect(root.indexOf("Activation receipt omits required boot components")).toBeLessThan(root.indexOf('const { ServeScript }', root.indexOf('const attempt = async')));
});
