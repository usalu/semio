/** 🩺️ Confirms the parallel release checks cover every current revision. */
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const [list, proofs] = process.argv.slice(2);
const paths = (await readFile(list, "utf8")).trim().split("\n");
const hash = text => createHash("sha256").update(text).digest("hex");
let ready = 0;
for (const path of paths) {
  const text = await readFile(path, "utf8");
  const revision = "sha256:" + hash(text.replaceAll("\r\n", "\n"));
  const evidence = await readFile(join(proofs, hash(revision + "[]")), "utf8").catch(error => {
    if (error.code === "ENOENT") return null;
    throw error;
  });
  if (!evidence) continue;
  const proof = JSON.parse(evidence);
  if (proof.revision === revision && Array.isArray(proof.issues) && proof.issues.length === 0) ready++;
}
console.log(JSON.stringify({ ready, total: paths.length }));
if (ready !== paths.length) process.exitCode = 1;
