/** 💡️ Guards the single retained inference owner and workspace initialization. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("the workspace declares and initializes its retained inference owner once", () => {
  const facade = readFileSync(new URL("../💡️inference-facade/🦀️.rs", import.meta.url), "utf8");
  const open = readFileSync(new URL("../🛂️gateway-backend/🏗️open-and-discovery/🦀️.rs", import.meta.url), "utf8");
  const count = (text: string, expression: RegExp) => [...text.matchAll(expression)].length;
  using db = new Database(":memory:");
  const observed = db.query("SELECT ?1 AS modules, ?2 AS exports, ?3 AS initializers").get(count(facade, /\bmod retained_guest_results\s*;/gu), count(facade, /\bpub use retained_guest_results::\{GuestInferenceSource,\s*RetainedGuestInferences\}\s*;/gu), count(open, /\bretained_guest_inferences\s*:/gu));
  expect(observed).toEqual({ modules: 1, exports: 1, initializers: 1 });
});
