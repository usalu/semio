import Ajv from "ajv";
import { readFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";

const root = resolve("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any");
const fixture = JSON.parse(readFileSync(resolve(root, "👁️viewer/🖼️scene/🧪️tests/🧫️fixtures/linked-target-scale.json"), "utf8"));
let checked = 0;
const walk = (directory: string) => {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = resolve(directory, entry.name);
    if (entry.isDirectory()) { walk(path); continue; }
    if (entry.name !== "🔣️.json") continue;
    const { definitions } = JSON.parse(readFileSync(path, "utf8"));
    if (!definitions?.ContainerShape3d) continue;
    const ajv = new Ajv({ strict: false });
    const check = ajv.compile({ definitions, $ref: "#/definitions/ContainerShape3d" });
    const target = { kind: "meshChild", child: fixture.child, scale: fixture.after };
    if (!check(target) || check({ ...target, scale: undefined }) || check({ ...target, scale: [2,0,3] }) || check({ ...target, scale: [2,3] }))
      throw Error("Linked target scale contract differs at " + path);
    if (definitions.Shape3d) {
      const part = ajv.compile({ definitions, $ref: "#/definitions/Shape3d" });
      if (!part({ kind: "meshChild", child: fixture.child }) || part(target))
        throw Error("Linked part shape leaked target scale at " + path);
    }
    checked += 1;
  }
};
walk(resolve(root, "🧬️schema"));
if (checked !== 15) throw Error("Expected to verify 15 schema facets");
console.log("Ajv validated all 15 linked target shape schema facets.");
