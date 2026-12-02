import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import cases from "./🔁️workflow.json";
import { prepareWorkflowPluginV1 } from "../🔁️workflow/🟦️.ts";

test("workflow drops prepare the exact plugin before resolving its app", async () => {
  const valid = new Ajv().compile({ type:"array", items:{type:"object",required:["name","warm","outcome","current","ready","requests"],properties:{name:{type:"string"},warm:{type:"boolean"},outcome:{enum:["active","unavailable","cancelled"]},current:{type:"boolean"},ready:{type:"boolean"},requests:{type:"integer"}}} }); expect(valid(cases)).toBe(true);
  for (const row of cases) { let loaded = row.warm, calls = 0, current = true; const result = await prepareWorkflowPluginV1("gis", () => current, () => loaded, async id => { expect(id).toBe("gis"); calls++; loaded = row.outcome === "active"; current = row.current; return {active: loaded ? [id] : []}; }); expect(result).toBe(row.ready); expect(calls).toBe(row.requests); }
});

test("registration completes before a single spawn and stale ownership stops it", async () => {
  for (const stale of [false, true]) {
    const events: string[] = []; let live = true, loaded = false;
    const ready = await prepareWorkflowPluginV1("gis", () => live, () => loaded, async () => { events.push("activate"); loaded = true; return {active:["gis"]}; }, async () => { events.push("register"); if (stale) live = false; return true; });
    if (ready) events.push("spawn");
    expect(events).toEqual(stale ? ["activate", "register"] : ["activate", "register", "spawn"]);
  }
});

test("signed Studio input prepares and registers before guest dispatch", () => {
  const input = readFileSync(new URL("../../../🖱️shell-actions/🧭️input-funnel/🟦️.ts", import.meta.url), "utf8");
  expect(input).toContain('core.catalog.plugins.some(row => row.pluginId === args.pluginId)');
  expect(input).toContain('commandId: "setAppRegistrations"');
  expect(input).toContain('result.outcome === "guest-applied"');
  expect(input.indexOf("await prepareWorkflowPluginV1(")).toBeLessThan(input.indexOf("const verb = programVerbV1(action)"));
  const replay = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
  expect(replay.indexOf("await prepareWorkflowPluginV1(")).toBeLessThan(replay.indexOf("workflowArtifactCreationRequestV1(catalog, app"));
});
