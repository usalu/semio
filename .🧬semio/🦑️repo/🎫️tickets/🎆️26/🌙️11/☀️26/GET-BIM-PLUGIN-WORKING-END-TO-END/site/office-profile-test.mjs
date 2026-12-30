import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { officeProfileFailures } from "./office-profile-gate.mjs";
const input = JSON.parse(await readFile(new URL("./office-profile-vectors.json", import.meta.url)));
const clone = value => structuredClone(value);
assert.deepEqual(officeProfileFailures(input), []);
const normalized = clone(input); normalized.reopened.beams["bm-canopy-1"].name = "Normalized"; normalized.saved.beam_types["bt-hea-300"].name = "Normalized"; assert.deepEqual(officeProfileFailures(normalized), []);
for (const mutate of [
  x => delete x.source.beams["bm-canopy-1"],
  x => delete x.reopened.beams["beam-other"],
  x => delete x.saved.beams["bm-canopy-1"],
  x => x.saved.beams["bm-canopy-1"].axis.Line.end.x = 17,
  x => delete x.source.beams["bm-canopy-1"].axis,
  x => delete x.reopened.families["fam-hea-300"],
  x => x.saved.beam_types["bt-hea-300"].profile = { Rectangle: { width: .3, depth: .29 } },
  x => x.ifc.first.targets["bm-canopy-1"].volume = 0,
  x => x.ifc.saved.targets["bm-canopy-2"].volume = .522,
  x => x.ifc.saved.targets["bm-canopy-1"].extents[0] = .2,
  x => x.ifc.saved.targets["bm-canopy-1"].section.pop(),
  x => x.ifc.saved.targets["bm-canopy-1"].watertight = false,
  x => x.ifc.saved.targets["bm-canopy-1"].guid = "other",
  x => x.ifc.saved.tags.pop(),
  x => x.ifc.saved.guids["beam-other"] = "DDDDDDDDDDDDDDDDDDDDDD",
  x => delete x.ifc,
  x => x.ifc.version = "unknown",
]) { const changed = clone(input); mutate(changed); assert.notEqual(officeProfileFailures(changed).length, 0); }
console.log("PASS: Office family identity, count, geometry and reload/save vectors; display names may change");
