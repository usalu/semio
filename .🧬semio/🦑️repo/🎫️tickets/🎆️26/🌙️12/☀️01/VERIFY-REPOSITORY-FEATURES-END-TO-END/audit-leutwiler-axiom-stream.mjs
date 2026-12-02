import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { createReadStream, createWriteStream } from "node:fs";
import { mkdir, stat, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createZstdDecompress } from "node:zlib";
import { verifyAxiomReports } from "../../../../../../../👴️leutwiler/💤️realparts-of-powers-z-n/🧘️lean/✅️axiom-report/🟦️.ts";

const root = join(import.meta.dirname, "🗑️generated", "lean");
const binary = "lean-4.34.0-darwin_aarch64";
const archive = join(root, "core.tar.zst");
const expected = "69f263fa6e21bbc2466bbfb1affcd92479ee2714c883a07de548e099a5922932";
await mkdir(root, { recursive: true });

if ((await stat(archive).catch(() => undefined))?.size !== 561666156) {
  const response = await fetch(`https://github.com/leanprover/lean4/releases/download/v4.34.0/${binary}.tar.zst`, { signal: AbortSignal.timeout(300000) });
  if (!response.ok || response.body === null) throw new Error(`Lean core download failed with HTTP ${response.status}`);
  await pipeline(Readable.fromWeb(response.body), createWriteStream(archive));
}
const hash = createHash("sha256");
for await (const chunk of createReadStream(archive)) hash.update(chunk);
if (hash.digest("hex") !== expected) throw new Error("Lean core archive digest mismatch");
console.log("Verified official Lean 4.34.0 core archive");

async function tar(args) {
  const process = spawn("tar", args, { stdio: ["pipe", "pipe", "inherit"] });
  const result = new Promise((resolve, reject) => {
    process.once("error", reject);
    process.once("close", (status) => status === 0 ? resolve() : reject(new Error(`tar exited with ${status}`)));
  });
  const drain = (async () => {
    const chunks = [];
    for await (const chunk of process.stdout) chunks.push(chunk);
    return Buffer.concat(chunks).toString("utf8");
  })();
  const [, , stdout] = await Promise.all([pipeline(createReadStream(archive), createZstdDecompress(), process.stdin), result, drain]);
  return stdout;
}

const compiler = join(root, binary, "bin", "lean");
if (!(await stat(compiler).catch(() => undefined))) {
  const list = (await tar(["-tf", "-"])).split("\n");
  const roots = [`${binary}/bin/lean`, `${binary}/lib/lean/Init.olean`, `${binary}/lib/lean/Init/`];
  const extras = list.filter((entry) => entry.startsWith(`${binary}/lib/lean/Init.olean.`) || (entry.endsWith(".dylib") && !entry.includes("/clang/")));
  if (roots.some((entry) => !list.includes(entry))) throw new Error("Lean archive paths differ from the expected layout");
  if (list.filter((entry) => [...roots, ...extras].some((selected) => entry.startsWith(selected))).some((entry) => join(root, entry).length > 256)) throw new Error("Lean probe would exceed the allowed path length");
  await tar(["-xf", "-", "-C", root, ...roots, ...extras]);
}

const path = join(root, "axioms.lean");
await writeFile(path, [
  "namespace RealPartsOfPowers",
  "theorem c_zero : True := True.intro",
  "theorem re_pow (P : Prop) : ¬¬P → P := Classical.byContradiction",
  "#print axioms c_zero",
  "#print axioms re_pow",
  "end RealPartsOfPowers",
].join("\n"));
const actual = execFileSync(compiler, [path], { encoding: "utf8" });
const reports = verifyAxiomReports(actual, ["c_zero", "re_pow"]);
if (!reports.some((line) => line.includes("does not depend on any axioms")) || !reports.some((line) => line.includes("Classical.choice"))) throw new Error("The runtime did not exercise both Lean report forms");
console.log(actual.trim());
