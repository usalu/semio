import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { studioWatchEventV1 } from "../👁️watch/🟦️.ts";
import cases from "./👁️watch-frames.json";

test("Repo watch frames produce events admitted by the OS schema", () => {
  const schema = JSON.parse(readFileSync(new URL("../../../../../../💻️os/🔨️modules/🏃️run/👁️watch/🧬️schema/🔣️.json", import.meta.url), "utf8"));
  const validate = new Ajv().compile(schema);
  for (const row of cases) {
    const event = studioWatchEventV1(row.frame);
    expect(event).toEqual(row.event);
    if (event) expect(validate(event)).toBe(true);
  }
  const large = { v: 1, t: "batch", c: Array.from({ length: 300 }, () => ["m", 0, "x".repeat(4096)]) };
  expect(studioWatchEventV1(large)).toEqual({ version: 1, overflow: true, paths: [] });
  expect(() => studioWatchEventV1({ v: 1, t: "bye" })).toThrow();
});
