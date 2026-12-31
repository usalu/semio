import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rename, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import vectors from "./receipt-cas.json" with { type: "json" };
import { parseSitePromoteArgsV1, promoteSiteV1, sitePromotionReceiptTextV1 } from "../📤️publication/🟦️.ts";
import { prepareStaticSiteInstallationV1, withStaticSitePublicationLockV1 } from "../../🚚️distribution/🌐️static-site/📤️installation/🟦️.ts";

const digest = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");

test("destination receipt condition follows the independent schema and CLI", () => {
  const validate = new Ajv({ strict: false }).compile({ ...schema.$defs.SitePromotionV1, $defs: schema.$defs });
  const base = { candidate: "candidate", receiptSha256: "a".repeat(64), destination: "destination" };
  const args = ["--candidate", base.candidate, "--receipt-sha256", base.receiptSha256, "--destination", base.destination];
  for (const value of vectors.valid) {
    expect(validate({ ...base, expectedDestinationReceipt: value })).toBe(true);
    expect(parseSitePromoteArgsV1([...args, "--expected-destination-receipt", value]).expectedDestinationReceipt).toBe(value);
  }
  for (const value of vectors.invalid) {
    expect(validate({ ...base, expectedDestinationReceipt: value })).toBe(false);
    expect(() => parseSitePromoteArgsV1([...args, "--expected-destination-receipt", value])).toThrow();
  }
});

test("promotion compares raw destination receipts and leaves stale targets untouched", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "cas-"));
  try {
    const candidate = join(root, "candidate"), destination = join(root, "destination");
    await mkdir(candidate);
    await mkdir(destination);
    const html = "<!doctype html><title>candidate</title>";
    await writeFile(join(candidate, "index.html"), html);
    const receipt = sitePromotionReceiptTextV1([{ path: "index.html", bytes: Buffer.byteLength(html), sha256: digest(html) }]);
    await writeFile(join(candidate, ".semio-site.json"), receipt);
    const request = { candidate, destination, receiptSha256: digest(receipt) };
    await promoteSiteV1({ ...request, expectedDestinationReceipt: "absent", dryRun: true });
    await expect(readFile(join(destination, ".semio-site.json"))).rejects.toThrow();
    await promoteSiteV1({ ...request, expectedDestinationReceipt: "absent" });
    const installed = await readFile(join(destination, ".semio-site.json"));
    await expect(promoteSiteV1({ ...request, expectedDestinationReceipt: "invalid" })).rejects.toThrow(/invalid expected/i);
    await withStaticSitePublicationLockV1(destination, async () => {
      for (const dryRun of [false, true]) await expect(promoteSiteV1({ ...request, expectedDestinationReceipt: digest(installed), dryRun })).rejects.toThrow(/already running/i);
    });
    for (const dryRun of [false, true]) {
      await expect(promoteSiteV1({ ...request, expectedDestinationReceipt: "absent", dryRun })).rejects.toThrow(/destination.*receipt/i);
      await expect(promoteSiteV1({ ...request, expectedDestinationReceipt: "0".repeat(64), dryRun })).rejects.toThrow(/destination.*receipt/i);
      expect(await readFile(join(destination, ".semio-site.json"))).toEqual(installed);
      await promoteSiteV1({ ...request, expectedDestinationReceipt: digest(installed), dryRun });
    }
    const { work } = await prepareStaticSiteInstallationV1(destination);
    await mkdir(join(work, "old"));
    await rename(join(destination, ".semio-site.json"), join(work, "old", ".semio-site.json"));
    await writeFile(join(destination, ".semio-site.json"), "interrupted");
    await writeFile(join(work, "journal.json"), JSON.stringify({ remove: [".semio-site.json"], add: [".semio-site.json"] }));
    await expect(promoteSiteV1({ ...request, expectedDestinationReceipt: digest(installed), dryRun: true })).rejects.toThrow(/recovered/i);
    await expect(promoteSiteV1({ ...request, expectedDestinationReceipt: digest("interrupted") })).rejects.toThrow(/destination.*receipt/i);
    expect(await readFile(join(destination, ".semio-site.json"))).toEqual(installed);
    await promoteSiteV1({ ...request, expectedDestinationReceipt: digest(installed) });
  } finally { await rm(root, { recursive: true, force: true }); }
});
