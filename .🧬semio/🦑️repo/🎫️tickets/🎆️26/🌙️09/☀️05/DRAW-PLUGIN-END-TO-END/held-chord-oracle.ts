import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { isEqual } from "lodash";
const root = process.cwd();
const base = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🕹️nudge-selection/🧪️tests/🧫️fixtures/⏸️hold.json";
const module = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏸️held-command/🟦️.ts";
const fixture = JSON.parse(await readFile(resolve(root, base), "utf8"));
const { createHeldCommandsV1 } = await import(resolve(root, module));
for (const row of fixture.cases) {
  const queued: (() => void)[] = [];
  const held = createHeldCommandsV1((flush: () => void) => queued.push(flush));
  const owner = { shell: {}, pluginId: "draw", appId: "editor", instanceId: 1, windowId: "canvas" };
  const sent: unknown[][] = [];
  for (const [verb, key, command] of row.events) {
    if (verb === "press") held.press(key, command, async (step: { hold: string; times?: number }) => { sent.push(step.hold === "step" ? [command, "step", step.times] : [command, step.hold]); }, owner);
    else if (verb === "release") held.release(key);
    else if (verb === "commit") held.commit();
    else if (verb === "cancel") held.cancel();
    else { await Promise.resolve(); for (const run of queued.splice(0)) run(); await Promise.resolve(); }
  }
  if (!isEqual(sent, row.sent) || held.open()) throw Error(`${row.name}: ${JSON.stringify(sent)}`);
}
console.log(`held chord oracle: ${fixture.cases.length} cases passed`);
