/** 🧾️ Verifies the publisher receipt and managed files of the candidate or Pages checkout. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile, realpath, stat } from "node:fs/promises";
import { isAbsolute, relative, resolve, sep } from "node:path";

/** 🧰 Checks a pinned Pages receipt, its managed files and the optional shared Board ABI. */
export async function verifyManagedSiteV1(directory: string, options: Readonly<{expectedHost?:string;expectedReceipt?:string;requirePuzzleBoard?:boolean;signal?:AbortSignal}> = {}) {
  const { expectedHost, expectedReceipt, requirePuzzleBoard, signal } = options;
  const root = await realpath(directory);
  const receiptBytes = await readFile(resolve(root, ".semio-site.json"), { signal });
  const receipt = JSON.parse(receiptBytes.toString("utf8"));
  const receiptSha256 = createHash("sha256").update(receiptBytes).digest("hex");
  if (expectedReceipt !== undefined && receiptSha256 !== expectedReceipt) {
    throw new Error(`Candidate receipt differs: expected ${expectedReceipt}, received ${receiptSha256}`);
  }
  if (receipt.version !== 1 || !Array.isArray(receipt.files)) throw new Error("Invalid site receipt");
  const seen = new Set<string>();
  let bytes = 0;
  for (const entry of receipt.files) {
    const { path, sha256, bytes: expectedBytes } = entry;
    if (typeof path !== "string" || isAbsolute(path) || path.includes("\\") || path.split("/").some((part) => !part || part === "." || part === "..") || seen.has(path)) {
      throw new Error(`Invalid managed path: ${path}`);
    }
    seen.add(path);
    const source = await realpath(resolve(root, path));
    if (relative(root, source) !== path.split("/").join(sep)) throw new Error(`Managed path resolves outside its declared location: ${path}`);
    const metadata = await stat(source);
    if (!metadata.isFile() || metadata.size !== expectedBytes) throw new Error(`Managed file size differs: ${path}`);
    const hash = createHash("sha256");
    let actualBytes = 0;
    for await (const chunk of createReadStream(source, { signal })) {
      hash.update(chunk);
      actualBytes += chunk.length;
    }
    if (actualBytes !== expectedBytes || hash.digest("hex") !== sha256) throw new Error(`Managed file integrity differs: ${path}`);
    bytes += actualBytes;
  }
  for (const required of ["index.html", "404.html", ".nojekyll"]) {
    if (!seen.has(required)) throw new Error(`Missing managed Pages file: ${required}`);
  }
  if (expectedHost && (await readFile(resolve(root, "CNAME"), { encoding: "utf8", signal })).trim() !== expectedHost) throw new Error(`CNAME does not match ${expectedHost}`);
  let puzzleBoardAsset: string | undefined;
  if (requirePuzzleBoard) {
    for (const path of seen) {
      if (!path.endsWith(".wasm")) continue;
      const asset = await readFile(resolve(root, path), { signal });
      if (asset.subarray(0, 8).toString("hex") !== "0061736d01000000") continue;
      const exports = new Set(WebAssembly.Module.exports(new WebAssembly.Module(asset)).map(({ name }) => name));
      if (exports.has("boardsession_loadBoardSnapshotJson") && exports.has("boardsession_annotationPaintStateJson")) {
        puzzleBoardAsset = path;
        break;
      }
    }
    if (!puzzleBoardAsset) throw new Error("No managed WebAssembly asset contains the shared Puzzle Board session");
  }
  return { managedFiles: seen.size, bytes, receiptSha256, host: expectedHost ?? null, puzzleBoardAsset };
}

if (import.meta.main) {
  const [, , directory, ...options] = process.argv;
  const expectedHost = options.find((option) => !option.startsWith("--"));
  const receiptOption = options.find((option) => option.startsWith("--receipt="));
  const expectedReceipt = receiptOption?.slice("--receipt=".length);
  const requirePuzzleBoard = options.includes("--require-puzzle-board");
  if (!directory || options.length !== Number(expectedHost !== undefined) + Number(receiptOption !== undefined) + Number(requirePuzzleBoard)
      || (expectedReceipt !== undefined && !/^[a-f0-9]{64}$/.test(expectedReceipt))) {
    throw new Error("Usage: verify-site.ts <directory> [custom-host] [--receipt=<sha256>] [--require-puzzle-board]");
  }
  console.log(JSON.stringify(await verifyManagedSiteV1(directory, { expectedHost, expectedReceipt, requirePuzzleBoard })));
}
