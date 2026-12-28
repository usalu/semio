import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import fixture from "./browser-name-observer-fixture.json" with { type: "json" };
import { observeBrowserDocumentNameV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/📛️name/🟦️.ts";

test("observer keeps the newest result and stops delivery after disposal", async () => {
  const pending: ((rows: readonly {id:string;name:string}[]) => void)[] = [], seen: (string|null)[] = [];
  let listener = () => {}, stopped = false;
  const stop = observeBrowserDocumentNameV1({ list: () => new Promise(resolve => pending.push(resolve)), subscribe: f => { listener = f; return () => { stopped = true; }; } }, fixture.key, value => seen.push(value));
  listener(); pending[1]!([{id:fixture.key,name:fixture.second}]); await Promise.resolve();
  pending[0]!([{id:fixture.key,name:fixture.first}]); await Promise.resolve();
  expect(seen).toEqual(fixture.expected);
  listener(); stop(); pending[2]!([{id:fixture.key,name:"late"}]); await Promise.resolve();
  expect(stopped).toBe(true); expect(seen).toEqual(fixture.expected);
});

test("shell exposes its named tab and name readers", () => {
  const file = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx";
  const exports = new Bun.Transpiler({loader:"tsx"}).scan(readFileSync(file,"utf8")).exports;
  expect(exports).toContain("browserDocumentTabV1"); expect(exports).toContain("useBrowserDocumentNameV1");
});
