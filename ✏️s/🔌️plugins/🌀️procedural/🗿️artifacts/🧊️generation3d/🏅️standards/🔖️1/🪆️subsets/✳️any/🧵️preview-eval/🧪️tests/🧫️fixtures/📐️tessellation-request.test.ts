import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync(new URL("./📐️tessellation-request.json", import.meta.url), "utf8"));
const source = readFileSync(new URL("../../🧊️preview-geometry/🧵️session/🦀️.rs", import.meta.url), "utf8");

describe("tessellation request contract", () => {
  it("emits exactly the neutral request members", () => {
    const body = source.split("let mut request_object = semio_framework_pack_json::Object::new();")[1]!.split("let request_json")[0]!;
    const keys = [...body.matchAll(/request_object\.insert\("([^"]+)"/g)].map((match) => match[1]).sort();
    expect(keys).toEqual(Object.keys(fixture).sort());
  });
});
