import Ajv from "ajv";
import { readFileSync } from "node:fs";
const root = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema";
const schema = path => JSON.parse(readFileSync(`${root}/${path}`, "utf8"));
const ajv = new Ajv({ strict: false });
const leaf = ajv.compile(schema("🧬️mutations/🚧️change-obstacle/🧬️schema/🔣️.json"));
const union = ajv.compile(schema("🧬️mutations/🔣️.json"));
const diff = ajv.compile(schema("🔺️diff/🔣️.json"));
const obstacle = { id: "bar", x: 0, y: 0, z: 0, width: 1, depth: 2, height: 3 };
for (const value of [{ containerId: "c", obstacleId: "bar", replacement: obstacle }, { containerId: "c", obstacleId: "bar", expected: obstacle }, { containerId: "c", obstacleId: "bar", expected: obstacle, replacement: obstacle }]) {
  if (!leaf(value) || !union({ mutation: "changeObstacle", ...value })) throw Error("valid mutation refused");
}
if (leaf({ containerId: "c" }) || union({ mutation: "changeObstacle", containerId: "c" })) throw Error("invalid mutation admitted");
if (!diff({ containers: { modified: [{ id: "c", patch: { obstacles: [{ id: "bar", replacement: obstacle }] } }] } })) throw Error(JSON.stringify(diff.errors));
if (diff({ containers: { modified: [{ id: "c", patch: { obstacles: [{ replacement: obstacle }] } }] } })) throw Error("invalid diff admitted");
console.log("obstacle schemas: valid and invalid cases passed");
