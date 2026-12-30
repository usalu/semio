import { stat } from "node:fs/promises";
import { readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { join } from "node:path";
import schema from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };

export function checkPagesSizeV1(files: readonly { path: string; bytes: number }[], receiptBytes: number) {
  const { maxFileBytes: maxFile, maxTotalBytes: maxSite } = schema["x-semio-host-limits"];
  if (!Number.isSafeInteger(receiptBytes) || receiptBytes < 0 || files.some(f => !Number.isSafeInteger(f.bytes) || f.bytes < 0)) throw new Error("Invalid file extent");
  const total = files.reduce((sum, f) => sum + f.bytes, receiptBytes);
  if (!Number.isSafeInteger(total)) throw new Error("Site extent exceeds safe integer");
  const largest = [...files, { path: SITE_MANIFEST, bytes: receiptBytes }].sort((a, b) => b.bytes - a.bytes);
  const oversize = largest.filter(f => f.bytes > maxFile).map(f => f.path);
  return { ok: oversize.length === 0 && total <= maxSite, total, maxSite, maxFile, oversize, largest: largest.slice(0, 10) };
}

if (import.meta.main) {
  const [candidate, digest] = process.argv.slice(2);
  if (!candidate || !/^[0-9a-f]{64}$/.test(digest ?? "")) throw new Error("Usage: pages-size.ts <candidate> <accepted-receipt-sha256>");
  const checked = await readSitePromotionCandidateV1(candidate, digest!);
  const result = checkPagesSizeV1(checked.files, (await stat(join(candidate, SITE_MANIFEST))).size);
  console.log(JSON.stringify({ release: checked.release, ...result, scope: "candidate only; destination retained and unmanaged files require separate accounting" }, null, 2));
  if (!result.ok) process.exitCode = 1;
}
