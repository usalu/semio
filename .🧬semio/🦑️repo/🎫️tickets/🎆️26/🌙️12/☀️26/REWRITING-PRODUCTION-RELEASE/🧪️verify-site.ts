/** 🧾️ Verifies the publisher receipt and managed files of the candidate or Pages checkout. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile, realpath, stat } from "node:fs/promises";
import { isAbsolute, relative, resolve, sep } from "node:path";

const [, , directory, expectedHost] = process.argv;
if (!directory) throw new Error("Usage: verify-site.ts <directory> [custom-host]");
const root = await realpath(directory);
const receiptBytes = await readFile(resolve(root, ".semio-site.json"));
const receipt = JSON.parse(receiptBytes.toString("utf8"));
const receiptSha256 = createHash("sha256").update(receiptBytes).digest("hex");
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
  for await (const chunk of createReadStream(source)) {
    hash.update(chunk);
    actualBytes += chunk.length;
  }
  if (actualBytes !== expectedBytes || hash.digest("hex") !== sha256) throw new Error(`Managed file integrity differs: ${path}`);
  bytes += actualBytes;
}
for (const required of ["index.html", "404.html", ".nojekyll"]) {
  if (!seen.has(required)) throw new Error(`Missing managed Pages file: ${required}`);
}
if (expectedHost && (await readFile(resolve(root, "CNAME"), "utf8")).trim() !== expectedHost) throw new Error(`CNAME does not match ${expectedHost}`);
console.log(JSON.stringify({ managedFiles: seen.size, bytes, receiptSha256, host: expectedHost ?? null }));
