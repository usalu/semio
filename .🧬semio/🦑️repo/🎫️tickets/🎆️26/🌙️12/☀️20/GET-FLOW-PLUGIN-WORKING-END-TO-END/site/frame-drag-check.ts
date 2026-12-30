import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";

const read = (file: string) => JSON.parse(readFileSync(new URL(file, import.meta.url), "utf8"));
const schema = read("frame-drag.schema.json"), fixture = read("frame-drag.cases.json");
const valid = new Ajv({ strict: true, allErrors: true }).compile(schema);
if (!valid(fixture)) throw new Error(JSON.stringify(valid.errors));
const owner = await import(resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🗒️annotations/🟦️.ts"));
const members = (state: any, id: string): string[] => {
  const frame = state.annotations.find((entry: any) => entry.id === id && entry.kind === "canvasFrame");
  return frame ? [...owner.annotationMembers(frame, owner.nodeBoxes(state.nodes), state.annotations)].sort() : [];
};
for (const row of fixture.cases) {
  const down = members(row.down, row.frame), release = members(row.release, row.frame);
  const frame = row.down.annotations.find((entry: any) => entry.id === row.frame);
  const emitted = owner.annotationMoveOperation(frame, 10, 0, "gesture");
  if (JSON.stringify(emitted) !== JSON.stringify({ operation: "moveFrame", gestureId: "gesture", nodeId: row.frame, dx: 10, dy: 0 }))
    throw new Error(`Unexpected actual frame move row: ${row.id}`);
  const decision = down.length > 0 && JSON.stringify(down) === JSON.stringify(release) ? "commit" : "refuse";
  if (JSON.stringify(down) !== JSON.stringify(row.expected.down) || JSON.stringify(release) !== JSON.stringify(row.expected.release) || decision !== row.expected.policy)
    throw new Error(`Renderer geometry or hypothetical drift law differs: ${row.id}`);
}
if (valid({ ...fixture, unexpected: true })) throw new Error("Schema accepted an unknown field");
console.log(`Renderer geometry and Ajv fixture check passed: ${fixture.cases.length} cases`);
