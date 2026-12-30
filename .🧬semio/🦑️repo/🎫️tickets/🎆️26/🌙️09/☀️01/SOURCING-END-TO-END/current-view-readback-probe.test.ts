import { expect, test } from "bun:test";
import fixture from "./current-view-readback.json";
import Ajv from "ajv";

test("readback frame uses byte-counted identities and exact network integers", () => {
  const schema = { type: "object", additionalProperties: false, required: ["objectId", "imageId", "sha256", "byteLength", "width", "height", "revision", "request", "cases"], properties: { objectId: {type:"string", minLength:1}, imageId:{type:"string",minLength:1}, sha256:{type:"string",pattern:"^[0-9a-f]{64}$"}, byteLength:{type:"integer",minimum:1}, width:{type:"integer",minimum:1}, height:{type:"integer",minimum:1}, revision:{type:"string",pattern:"^[0-9a-f]{16}$"}, request:{type:"string"}, cases:{type:"array",minItems:4,items:{type:"object"}} } };
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const part=(s:string)=>Buffer.concat([Buffer.from(`${Buffer.byteLength(s)}:`),Buffer.from(s)]);
  const tail=Buffer.alloc(16);tail.writeBigUInt64BE(BigInt(fixture.byteLength));tail.writeUInt32BE(fixture.width,8);tail.writeUInt32BE(fixture.height,12);
  expect(Buffer.concat([part(fixture.objectId),part(fixture.imageId),Buffer.from(fixture.sha256),Buffer.from(tail.toString("hex"))]).toString()).toBe(fixture.request);
  expect(Buffer.from(fixture.revision,"hex").readBigUInt64BE()).toBe(42n);
});

test("descriptor oracle distinguishes every stored PNG attribute", () => {
  for (const row of fixture.cases) {
    const matches = row.uri === `blob:${fixture.sha256}` && row.sha256 === fixture.sha256 && row.mediaType === "image/png" && row.byteLength === fixture.byteLength && row.width === fixture.width && row.height === fixture.height;
    expect(matches).toBe(row.match);
  }
});
