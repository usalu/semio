/** 🧭️ Checks the source-backed Forms demo route used by the browser replay. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { runtimeComponentClosure } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟨️.mjs";
import plugins from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json";
import playgrounds from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json";

test("the shipped Forms demo and runtime closure admit the real procedural preview", () => {
  const root = resolve(import.meta.dir, "../../../../../../..");
  const demo = readFileSync(resolve(root, "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🎬️demo/🗣️.dsl.semio"), "utf8");
  const steps = [...demo.matchAll(/\{ id=(identity|geometry) title=/g)].map(match => match[1]);
  expect(steps).toEqual(["identity", "geometry"]);
  expect(demo).toContain('id=geometry label="Hexagonal Column" kind=buildingComponent');
  expect(demo).toContain("example-id=hexagonal-mushroom-column");
  const playground = playgrounds.find(row => row.variant === "forms");
  expect(playground?.examples).toContain("demo");
  expect(runtimeComponentClosure(plugins, [{ id: "forms", appScoped: true }])).toEqual(["forms", "playbook", "playbook-module-procedural"]);
});
