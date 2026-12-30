import { packedDescriptorPathV1 } from "./wfc-packed-label.ts";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { copyFile, mkdir, mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { closeStaticSite, serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

/** 📌 Verifies the independently supplied publication receipt pin. */
export function packedReceiptDigestV1(receipt: Uint8Array, expected = process.env.WFC_PACKED_RECEIPT_SHA256): string {
  assert.ok(expected && /^[a-f0-9]{64}$/u.test(expected), "Supply the SHA-256 publication receipt pin");
  const digest = createHash("sha256").update(receipt).digest("hex");
  assert.equal(digest, expected, "Packed publication receipt digest");
  return digest;
}

/** 🛡️ Serves a private copy whose receipt and every file were verified before listening. */
export async function servePackedSiteV1(folder: string, pin: string) {
  const root = await realpath(folder);
  const receipt = await readFile(join(root, SITE_MANIFEST));
  packedReceiptDigestV1(receipt, pin);
  await readSitePromotionCandidateV1(root, pin);
  const { files } = JSON.parse(receipt.toString("utf8")) as { files: { path: string }[] };
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const held = await mkdtemp(join(generated, "q-"));
  const remove = () => rm(held, { recursive: true, force: true });
  try {
    for (const { path } of files) {
      const target = join(held, path);
      assert.ok(target.length <= 256, "Packed verification path exceeds 256 characters: " + path);
      await mkdir(dirname(target), { recursive: true });
      await copyFile(join(root, path), target, constants.COPYFILE_FICLONE);
    }
    await writeFile(join(held, SITE_MANIFEST), receipt);
    const candidate = await readSitePromotionCandidateV1(held, pin);
    const { server, origin } = await serveStaticSite(held);
    return {
      origin,
      async readWfcDescriptor() {
        const path = packedDescriptorPathV1(candidate.release);
        assert.equal(files.filter(file => file.path === path).length, 1, "Expected one receipt-listed file: " + path);
        return readFile(join(held, path));
      },
      async close() {
        try { await closeStaticSite(server); }
        finally { await remove(); }
      },
    };
  } catch (error) {
    await remove();
    throw error;
  }
}
