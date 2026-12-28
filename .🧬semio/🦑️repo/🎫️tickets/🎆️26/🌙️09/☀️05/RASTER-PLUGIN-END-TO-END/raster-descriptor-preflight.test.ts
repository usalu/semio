import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inspectRasterDescriptorV1 } from "./raster-descriptor-preflight.ts";
import { decodePackValue, encodePackValue, packValueToExactJson } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
import { APP_CHANNEL_VERSION } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts";
import { encodeComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { componentSourcesV1, encodeComponentSourcesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import cases from "./raster-descriptor-preflight-fixture.json" with { type: "json" };

test("descriptor receipt and byte admission vectors", () => {
  const generated = join(import.meta.dir, "🗑️generated"); mkdirSync(generated, { recursive: true });
  const root = mkdtempSync(join(generated, "descriptor-test-")), owner = join(root, "owner"), browser = join(root, "browser");
  mkdirSync(owner); mkdirSync(browser);
  try {
    const source = readFileSync("🌎️hub/🧩️compositions/🖨️raster/🧩️component/🛂️.descriptor.semio");
    const value = decodePackValue(source) as any; value.executionProtocol.appChannelVersion = APP_CHANNEL_VERSION;
    const pack = Buffer.from(encodePackValue(value)), json = JSON.stringify(packValueToExactJson(value), null, 2) + "\n";
    const sources = componentSourcesV1([["Cargo.toml", "1".repeat(64)]]), sha = createHash("sha256").update(pack).digest("hex");
    const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧪️tests/🧫️fixtures/🔣️.json", "utf8")).receipts[0].value;
    const receipt = { ...fixture, pluginId: "raster", packageId: "semio:raster", semanticDescriptorSha256: sha, sourceTreeDigest: sources.sourceTreeDigest };
    for (const dir of [owner,browser]) { writeFileSync(join(dir,"🔣️.json"),json); writeFileSync(join(dir,"🛂️.descriptor.semio"),pack); }
    writeFileSync(join(browser,"🧾️sources.json"),encodeComponentSourcesV1(sources));
    for (const row of cases.cases) {
      writeFileSync(join(browser,"🔣️.json"),row.id === "json-diff" ? json.replace(/"version": "/u, '"version": "9') : row.id === "json-spelling" ? json + " " : json);
      writeFileSync(join(browser,"🧾️receipt.json"),encodeComponentReceiptV1({ ...receipt, ...(row.id === "receipt-digest" ? { semanticDescriptorSha256: "2".repeat(64) } : {}), ...(row.id === "source-digest" ? { sourceTreeDigest: "3".repeat(64) } : {}), ...(row.id === "prototype" ? { profile: "prototype" } : {}) }));
      if (row.pass) { const result = inspectRasterDescriptorV1(browser,owner); expect(result.semanticSha256).toBe(sha); expect(result.wasmBytesVerified).toBe(false); }
      else expect(() => inspectRasterDescriptorV1(browser,owner)).toThrow();
    }
  } finally { rmSync(root,{ recursive: true, force: true }); }
});
