import { createHash } from "node:crypto";
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { planRemodelAdoptionsV1 } from "./📜️plan-remodel-adoptions.ts";

const destination = "/Users/ueli/Documents/remodel.semio-tech.com";
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const candidate = await mkdtemp(join(generated, "adoption-checkout-"));
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
try {
  const index = Buffer.concat([await readFile(join(destination, "index.html")), Buffer.from("\n")]);
  await writeFile(join(candidate, "index.html"), index);
  const receipt = Buffer.from(JSON.stringify({ version: 1, files: [{ path: "index.html", bytes: index.length, sha256: sha(index) }] }));
  await writeFile(join(candidate, ".semio-site.json"), receipt);
  const grants = await planRemodelAdoptionsV1({ candidate, receiptSha256: sha(receipt), destination });
  console.log(JSON.stringify({ grants }));
} finally { await rm(candidate, { recursive: true, force: true }); }
