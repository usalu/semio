import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { assertOneBrowserStore } from "./one-browser-store.mjs";

for (const { names, fails } of JSON.parse(readFileSync(new URL("./one-browser-store.cases.json", import.meta.url), "utf8")))
  test(`${fails ? "refuses" : "admits"} ${names.join(", ") || "no database"}`, () => fails ? assert.throws(() => assertOneBrowserStore(names), /Two browser stores/) : assertOneBrowserStore(names));
