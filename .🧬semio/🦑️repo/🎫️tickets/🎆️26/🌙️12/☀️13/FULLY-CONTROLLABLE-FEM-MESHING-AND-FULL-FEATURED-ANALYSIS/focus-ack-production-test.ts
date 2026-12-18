import assert from "node:assert/strict";
import { resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../..");
const base = resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/🎯️focus-ack");
const { RetainedPanelFocusGate } = await import(resolve(base, "🟦️.ts"));
const cases = await Bun.file(resolve(base, "🧪️tests/🧫️fixtures/🔣️cases.json")).json();
for (const law of cases) {
  const gate = new RetainedPanelFocusGate();
  for (const event of law.events) {
    switch (event.kind) {
      case "focus": gate.focus(event.address); break;
      case "retire": gate.retire(event.address); break;
      case "request": gate.request(event.address); break;
      case "failed": case "cancelled": gate.cancel(event.address); break;
      case "resolved": gate.resolve(event.resolution); break;
      case "installed": gate.install(event.resolution); break;
      case "dispatch": assert.equal(gate.permits(event.address, event.treeRevision), event.allowed, law.name); break;
    }
  }
}
console.log(`PASS ${cases.length} production focus-gate vectors`);
