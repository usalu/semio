/** 🔬️ Example `demo`: the leaf names its slug and the package ships real zip content. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { ID } from "../../🟦️.ts";

const bytes = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../🖼️assets/🧪️example/📚️.idml"));

test("the leaf id is the slug", () => expect(ID).toBe("demo"));

test("the package is a non-empty zip archive", () => {
  expect(bytes.length).toBeGreaterThan(0);
  expect(bytes.subarray(0, 2).toString("latin1")).toBe("PK");
});
