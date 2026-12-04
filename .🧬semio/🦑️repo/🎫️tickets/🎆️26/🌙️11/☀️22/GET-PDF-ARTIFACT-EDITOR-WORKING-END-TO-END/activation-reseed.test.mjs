import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { validateReseedEvidence } from "./activation-reseed-check.mjs";
import cases from "./activation-reseed-cases.json" with { type: "json" };

test("reseed requires the exact retained roster, custody and installed identities", async () => {
 const evidence = JSON.parse(await readFile(new URL("./🗑️generated/s-local-ofStnd/evidence.json", import.meta.url), "utf8"));
 for (const row of cases) {
  const value=structuredClone(evidence),custody=Object.fromEntries(value.compiled.map(item=>[item.pluginId,item.componentSha256])),installed=Object.fromEntries(value.activated.map(item=>[item.pluginId,item.artifactSha256]));
  if(row.change==="missing") value.activated.pop();
  if(row.change==="duplicate") value.compiled[1].pluginId="space";
  if(row.change==="raw") custody.stdio="a".repeat(64);
  if(row.change==="installed") installed.space="b".repeat(64);
  if(row.change==="extra") value.activated.push({pluginId:"extra",artifactSha256:"c".repeat(64)});
  let accepted=true;try{validateReseedEvidence(value,custody,installed);}catch{accepted=false;}assert.equal(accepted,row.accepted,row.name);
 }
});
