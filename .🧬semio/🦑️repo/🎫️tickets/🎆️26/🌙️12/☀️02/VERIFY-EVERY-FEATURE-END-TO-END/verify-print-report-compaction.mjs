import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [implementation, ...pdfs] = process.argv.slice(2);
const { compactPrintPdfRepresentationV1 } = await import(pathToFileURL(resolve(implementation)).href);
const hash = (bytes) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
for (const pdf of pdfs) {
  const input = new Uint8Array(await Bun.file(pdf).arrayBuffer());
  const progress = new Map();
  const compact = await compactPrintPdfRepresentationV1(input, AbortSignal.timeout(90_000), async ({phase, completed}) => {
    progress.set(phase, completed);
    await Bun.sleep(0);
  });
  assert.equal(new TextDecoder().decode(compact.subarray(0, 5)), "%PDF-");
  assert.ok(compact.byteLength <= input.byteLength);
  await Bun.write(pdf.replace(/\.pdf$/u, "-compact.pdf"), compact);
  console.log(JSON.stringify({pdf, originalBytes: input.byteLength, compactBytes: compact.byteLength,
    originalSha256: hash(input), compactSha256: hash(compact), progress: Object.fromEntries(progress)}));
}
