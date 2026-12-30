import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const workspace = process.cwd();
const processRoot = join(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot");
const { checkoutSnapshotBaseV1, checkoutSnapshotIdV1, withProjectedCheckoutSnapshotV1 } = await import(join(processRoot, "🟦️.ts"));
const sourceDigest = "c44e416b9086ad41321dcd40d556faaac7eca72fa8df77882709d9fde3fa68c9";
const base = join(checkoutSnapshotBaseV1(workspace), checkoutSnapshotIdV1(sourceDigest));
const dwg = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📤️export";
const paths = ["📦️objects/🦀️.rs", "🧪️tests/➕️extended/🦀️.rs"].map(path => dwg + "/" + path);

async function digest(path: string): Promise<string> {
  return createHash("sha256").update(await readFile(path)).digest("hex");
}

const amendments = await Promise.all(paths.map(async path => {
  const [before, after] = await Promise.all([digest(join(base, path)), digest(join(workspace, path))]);
  return { path, before, after };
}));
const controller = new AbortController();
const abort = () => controller.abort();
process.once("SIGINT", abort);
process.once("SIGTERM", abort);
try {
  await withProjectedCheckoutSnapshotV1({
    workspace,
    sourceDigest,
    amendments,
    signal: controller.signal,
    onProgress: event => console.log(event.text),
  }, async snapshot => {
    const result = { root: snapshot.root, digest: snapshot.digest, sourceDigest, amendments };
    const generated = join(import.meta.dirname, "🗑️generated");
    await mkdir(generated, { recursive: true });
    await writeFile(join(generated, "layout-guest-source.json"), JSON.stringify(result, null, 2) + "\n");
    console.log(JSON.stringify(result));
  });
} finally {
  process.removeListener("SIGINT", abort);
  process.removeListener("SIGTERM", abort);
}
