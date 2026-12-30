#!/usr/bin/env repo
/** 🧪️ Runs every generation3d law module that has no test-file runner rule (exported zero-argument self-tests and import-time assertions). */
import { join, resolve } from "node:path";

const repoRoot = resolve(import.meta.dir, "../../../../../../..");
const root = join(repoRoot, "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any");
const modules = [
  "✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit",
  "✏️editor/🎮️commands/✅️flow-eval-resolve/🧪️tests/🔬️budget",
  "✏️editor/🎮️commands/🎚️set-widget-input/🧪️tests/🔬️unit",
  "✏️editor/🎮️commands/🥽️edit-mesh-selection/🧪️tests/🔬️unit",
  "✏️editor/🎮️commands/🧩️add-widget/🧪️tests/🔬️unit",
  "✏️editor/🎮️commands/🧭️navigate-graph/🧪️tests/🔬️unit",
  "✏️editor/🗣️terminology/🧪️tests/🔬️snapshot-fixture-asset",
  "✏️editor/🗣️terminology/🧪️tests/🔬️unit",
  "✏️editor/🧪️tests/🔬️mode-panels",
  "✏️editor/🧪️tests/🔬️tick-addressing",
  "✏️editor/🧪️tests/🕹️interaction-scope",
  "✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🫧️transient/🧪️tests/🔬️contract",
  "📚️examples/🧪️tests/🧩️geometry",
  "🚪️io/💾️binary/🧬️mutations/🧪️tests/🧬️semantic-wire",
  "🚪️io/🧪️tests/🔁️round-trip/🛡️authority",
  "🧪️tests/🔬️status-contract",
  "🧪️tests/🩹️gesture-rearm",
];
let failed = 0;
for (const relative of modules) {
  try {
    const loaded = (await import(join(root, relative, "🟦️.ts"))) as Record<string, unknown>;
    const laws = Object.entries(loaded).filter(([, value]) => typeof value === "function" && (value as Function).length === 0);
    const ran: string[] = [];
    for (const [name, law] of laws) ran.push(`${name}=${String(await (law as () => unknown)())}`);
    console.log(`PASS ${relative} ${ran.join(" ") || "(import-time only; no exported law)"}`);
  } catch (error) {
    failed++;
    console.log(`FAIL ${relative}\n${error instanceof Error ? (error.stack ?? error.message).split("\n").slice(0, 25).join("\n") : String(error)}`);
  }
}
console.log(`modules=${modules.length} failed=${failed}`);
process.exitCode = failed ? 1 : 0;
