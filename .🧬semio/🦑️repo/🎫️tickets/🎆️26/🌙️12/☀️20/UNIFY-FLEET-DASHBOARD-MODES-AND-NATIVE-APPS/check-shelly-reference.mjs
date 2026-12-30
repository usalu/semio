import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { readFleetPowerV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🔌️power/🟨️.mjs";

const power = new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🔌️power/🧪️power.json", import.meta.url);
const fixture = JSON.parse(readFileSync(power, "utf8"));
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
mkdirSync(generated, { recursive: true });
const storeRoot = mkdtempSync(join(generated, "shelly-reference-"));
try {
  const store = join(storeRoot, "v1", "fleet", "power");
  mkdirSync(store, { recursive: true });
  for (const [file, document] of Object.entries(fixture.files)) {
    writeFileSync(join(store, file), JSON.stringify(document));
  }
  const plugs = join(storeRoot, "plugs.json");
  writeFileSync(plugs, JSON.stringify(fixture.plugs));
  const result = readFleetPowerV1({ storeRoot, plugs, nowMs: fixture.nowMs, staleMs: fixture.staleMs });
  assert.deepStrictEqual(result, fixture.expected);
  console.log("The Node reference matches the shared fleet power fixture");
} finally {
  rmSync(storeRoot, { recursive: true, force: true });
}
