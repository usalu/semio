/** 🧬️ Verifies that the canonical Forms build contains the optimized cores recorded by the browser producer. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { createGunzip } from "node:zlib";
import { pipeline } from "node:stream/promises";
import { Writable } from "node:stream";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { readComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts";
import type { BrowserReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import receiptSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🧬️schema/🔣️.json" with { type: "json" };

const componentPackage = "semio-hub-forms-component";
const componentOwner = "🌎️hub/🧩️compositions/📋️forms/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser";
const moduleFiles = "🔌️plugin-modules/📋️forms";
const componentReceiptFile = "🧾️receipt.json";
const coreName = /^semio_hub_forms_component\.core\d*\.wasm$/u;
const gzipExtension = ".gz.bin";

/** 🔎️ Confirms component identity and compares each bounded decoded core with its exact producer digest. */
export async function verifyFormsCoresV1(candidateRoot: string, browserReceiptPath: string, signal: AbortSignal) {
  signal.throwIfAborted();
  const fail = () => Error("Forms browser cores differ from the producer receipt");
  const source = JSON.parse(await readFile(browserReceiptPath, { encoding: "utf8", signal }));
  if (validateJsonSchemaSubset(receiptSchema, source).length) throw fail();
  const receipt = source as BrowserReceiptV1;
  const root = join(candidateRoot, moduleFiles);
  const component = readComponentReceiptV1(join(root, componentReceiptFile));
  const { identity } = receipt;
  if (identity.plugin !== "forms" || identity.package !== componentPackage || identity.profile !== "release"
    || identity.owner !== componentOwner || component.pluginId !== "forms" || component.packageId !== "semio:forms" || component.profile !== identity.profile
    || component.sourceTreeDigest !== identity.sourceTreeDigest || component.provenanceSha256 !== identity.provenanceSha256) throw fail();
  const expected = receipt.files.filter(file => coreName.test(file.path));
  const expectedNames = expected.map(file => file.path + gzipExtension).sort();
  const actual = (await readdir(root, { withFileTypes: true }))
    .filter(row => row.name.endsWith(gzipExtension) && coreName.test(row.name.slice(0, -gzipExtension.length)));
  if (expected.length === 0 || !actual.every(row => row.isFile()) || JSON.stringify(actual.map(row => row.name).sort()) !== JSON.stringify(expectedNames)) throw fail();
  for (const core of expected) {
    let count = 0;
    const hash = createHash("sha256");
    const verifier = new Writable({
      write(bytes: Buffer, _encoding, done) {
        count += bytes.byteLength;
        if (count > core.bytes) return done(fail());
        hash.update(bytes);
        done();
      },
    });
    try {
      await pipeline(createReadStream(join(root, core.path + gzipExtension)), createGunzip(), verifier, { signal });
    } catch (error) {
      signal.throwIfAborted();
      throw Error("Cannot verify compressed Forms core " + core.path, { cause: error });
    }
    if (count !== core.bytes || hash.digest("hex") !== core.sha256) throw fail();
  }
  return { sourceCutDigest: identity.sourceCutDigest, sourceTreeDigest: identity.sourceTreeDigest, componentSha256: component.wasmSha256, cores: expected.length };
}

if (import.meta.main) {
  const [candidate, receipt] = process.argv.slice(2);
  if (!candidate || !receipt) throw Error("Specify the canonical output and browser producer receipt");
  const cancellation = new AbortController();
  process.once("SIGINT", () => cancellation.abort());
  console.log(JSON.stringify(await verifyFormsCoresV1(candidate, receipt, cancellation.signal)));
}
