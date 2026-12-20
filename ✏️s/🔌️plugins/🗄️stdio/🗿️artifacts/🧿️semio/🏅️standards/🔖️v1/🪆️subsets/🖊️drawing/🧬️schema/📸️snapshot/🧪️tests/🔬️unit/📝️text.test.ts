import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import { parseDrawNode } from "../../🟦️.ts";

test("drawing text retains source typography and rejects invalid metadata", () => {
  const at = { x: { bits: 0n }, y: { bits: 0n } };
  const metadata = { family: "Noto Sans, serif", size: "12px", transform: [1, 2, 3, 4, 5, 6] };
  const node = parseDrawNode({ kind: "text", value: "Grüße 世界", at, metadata });
  expect(node.kind === "text" && node.metadata).toEqual(metadata);
  for (const invalid of [{ family: "\u0001" }, { family: "é".repeat(2049) }, { size: -1 }, { transform: [1, 2, 3] }]) {
    expect(() => parseDrawNode({ kind: "text", value: "x", at, metadata: invalid })).toThrow();
  }
});

test("drawing metadata schema follows the shared source contract", () => {
  const read=(path:string)=>JSON.parse(readFileSync(new URL(path,import.meta.url),"utf8"));
  const drawing=read("../../🔣️.json"),source=read("../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🧬️layout/🌐️source/🧬️schema/🔣️.json");
  const metadata=drawing.$defs.DrawNode.properties.metadata;
  expect(metadata.properties.family).toEqual(source.$defs.sourceText);
  expect(metadata.properties.size.anyOf[1]).toEqual(source.$defs.sourceText);
  const validate=new Ajv2020({strict:false}).compile(metadata);
  expect(validate({family:"Noto Sans, serif",size:"125%",transform:[1,2,3,4,5,6]})).toBe(true);
  for(const family of ["", " ", "\u0001",String.fromCharCode(0xd800)])expect(validate({family})).toBe(false);
  expect(validate({family:"Noto 😀"})).toBe(true);
});
