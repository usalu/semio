import { expect, test } from "bun:test";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const scene = resolve("🧰️framework/🔨️modules/🖱️ui/🎬️scene");
const source = join(scene, "🛤️lanes/🟦️.ts"), generated = join(import.meta.dir, "🗑️generated/scene-overlay-1705.ts");
const old = "sceneFromLanes, sceneOverlayLaneText } from", replacement = "sceneFromLanes, sceneOverlayLaneText, sceneOverlayLaneWire } from";
const original = readFileSync(source, "utf8");
if (original.split(old).length !== 2) throw new Error("Expected the unrepaired export exactly once");
const isolated = original.replace(old, replacement).replace(/(["'])(\.\.\/[^"']+)\1/g, (_, quote, path) => `${quote}${pathToFileURL(resolve(dirname(source), path)).href}${quote}`);
mkdirSync(dirname(generated), { recursive: true });
writeFileSync(generated, isolated);

test("the repaired barrel exposes the original overlay wire and neutral fixture", async () => {
  try {
    const lane = await import(pathToFileURL(generated).href), contract = await import(pathToFileURL(join(scene, "🚚️lane-contract/🟦️.ts")).href);
    const fixture = JSON.parse(readFileSync(join(scene, "🧪️tests/🧫️fixtures/🚚️world3d-scene-lanes/🔣️.json"), "utf8"));
    expect(lane.sceneOverlayLaneWire).toBe(contract.sceneOverlayLaneWire);
    for (const { payload, wire } of fixture.overlayWire.cases) {
      expect(lane.sceneOverlayLaneWire(payload)).toBe(wire);
      expect(lane.sceneOverlayLaneText(wire)).toBe(payload);
    }
    for (const refusal of fixture.overlayWire.refusals) expect(lane.sceneOverlayLaneText(refusal)).toBeUndefined();
  } finally { rmSync(generated, { force: true }); }
});
