import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { admitPublishedReferenceV1, verifyReferencePairV1 } from "./📋️contract/🟦️.ts";

test("published reference schema agrees with independent validator", () => {
  const validate = new Ajv().compile(schema);
  for (const [value, valid] of [[fixture, true], [{ ...fixture, identity: "fresh" }, false], [{ ...fixture, rawComponentSha256: "bad" }, false], [{ ...fixture, cores: [] }, false], [{ ...fixture, cores: [{ ...fixture.cores[0], path: "../foreign.core.wasm" }] }, false]] as const) {
    expect(validate(value)).toBe(valid);
    if (valid) expect(() => admitPublishedReferenceV1(value)).not.toThrow(); else expect(() => admitPublishedReferenceV1(value)).toThrow();
  }
  expect(() => admitPublishedReferenceV1({ ...fixture, cores: [...fixture.cores, ...fixture.cores] })).toThrow();
});

import receipt from "../🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🧫️fixtures/🔣️.json" with { type: "json" };
import { selectedTranspileCoresV1 } from "../🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts";

test("cross-artifact identity and core coverage must agree", () => {
  const cores=selectedTranspileCoresV1(receipt as any), check=(r:unknown, mode:"prototype"|"release", component:string, raw:string, rows:typeof cores)=>verifyReferencePairV1(r,mode,component,raw,rows);
  expect(() => check(receipt,"release",receipt.componentReceiptSha256,receipt.rawComponentSha256,cores)).not.toThrow();
  expect(() => check(receipt,"prototype",receipt.componentReceiptSha256,receipt.rawComponentSha256,cores)).toThrow();
  expect(() => check(receipt,"release","0".repeat(64),receipt.rawComponentSha256,cores)).toThrow();
  expect(() => check(receipt,"release",receipt.componentReceiptSha256,"0".repeat(64),cores)).toThrow();
  expect(() => check(receipt,"release",receipt.componentReceiptSha256,receipt.rawComponentSha256,[])).toThrow();
  expect(() => check(receipt,"release",receipt.componentReceiptSha256,receipt.rawComponentSha256,[{...cores[0]!,sha256:"0".repeat(64)}])).toThrow();
});
