import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { Group, InstancedMesh, Line, LineSegments, Mesh, Points } from "three";
import { DecodedModelCache } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📦️model-cache/🟦️.ts";
import { isIconInstancedMesh, isIconLine, isIconMesh } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧊️scene-objects/🟦️.ts";
import vectors from "./bim-model-cache.vectors.json";

test("the decoded model cache evicts by both byte and count budgets and refreshes recency on read", () => {
  for (const { count, bytes, operations } of vectors) {
    const actual = new DecodedModelCache<{ key: string }>(count, bytes);
    using db = new Database(":memory:");
    db.exec("CREATE TABLE cache(key TEXT PRIMARY KEY, bytes INTEGER, age INTEGER)");
    const removeOverflow = db.query(`DELETE FROM cache WHERE key IN (
      SELECT key FROM (
        SELECT key, ROW_NUMBER() OVER (ORDER BY age DESC) AS position, SUM(bytes) OVER (ORDER BY age DESC) AS used
        FROM cache
      ) WHERE position > ? OR used > ?
    )`);
    for (const [age, action] of operations.entries()) {
      if ("bytes" in action) {
        actual.set(action.key, { key: action.key }, action.bytes);
        db.run("DELETE FROM cache WHERE key = ?", [action.key]);
        if (action.bytes <= bytes) db.run("INSERT INTO cache VALUES (?, ?, ?)", [action.key, action.bytes, age]);
        removeOverflow.run(count, bytes);
      } else {
        const observed = actual.get(action.key);
        const independentlyPresent = db.query("SELECT key FROM cache WHERE key = ?").get(action.key);
        expect(observed ?? null).toEqual(independentlyPresent);
        expect(Boolean(observed)).toBe(action.present);
        db.run("UPDATE cache SET age = ? WHERE key = ?", [age, action.key]);
      }
    }
  }
});

test("icon scene predicates identify actual Three meshes, instances and line variants", () => {
  const mesh = new Mesh();
  const instance = new InstancedMesh(mesh.geometry, mesh.material, 1);
  const scene = [new Group(), mesh, instance, new Line(), new LineSegments(), new Points()];
  expect(scene.map(isIconMesh)).toEqual([false, true, true, false, false, false]);
  expect(scene.map(isIconInstancedMesh)).toEqual([false, false, true, false, false, false]);
  expect(scene.map(isIconLine)).toEqual([false, false, false, true, true, false]);
});
