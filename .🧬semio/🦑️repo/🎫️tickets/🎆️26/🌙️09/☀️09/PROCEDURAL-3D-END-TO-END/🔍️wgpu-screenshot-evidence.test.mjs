import { expect, test } from "bun:test";
import Ajv from "ajv";
import { PNG } from "pngjs";
import cases from "./🐍️wgpu-screenshot-cases.json" with {type:"json"};
import schema from "./🐍️wgpu-screenshot-cases.schema.json" with {type:"json"};
import { screenshotEvidence } from "./🔍️wgpu-screenshot-evidence.mjs";

test("screenshot receipts describe the exact captured bytes", async () => {
  expect(new Ajv().validate(schema,cases)).toBe(true);
  for (const row of cases) {
    const bytes=Buffer.from(row.base64,"base64");
    const independent=Buffer.from(await crypto.subtle.digest("SHA-256",bytes)).toString("hex");
    expect(screenshotEvidence(row.path,bytes)).toEqual({path:row.path,bytes:row.bytes,sha256:row.sha256});
    expect(independent).toBe(row.sha256);
  }
  const png = new PNG({width:1,height:1});
  png.data.set([255,0,0,255]);
  const encoded = PNG.sync.write(png);
  const receipt = screenshotEvidence("row.png",encoded);
  expect(PNG.sync.read(encoded).data[0]).toBe(255);
  expect(receipt.bytes).toBe(encoded.length);
  expect(receipt.sha256).toBe(Buffer.from(await crypto.subtle.digest("SHA-256",encoded)).toString("hex"));
});
