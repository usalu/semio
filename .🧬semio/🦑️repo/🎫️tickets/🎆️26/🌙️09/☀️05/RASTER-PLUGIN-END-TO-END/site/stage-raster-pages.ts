import assert from "node:assert/strict";
import { appendFile, copyFile, mkdir, mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { userInfo } from "node:os";
import { join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { publishStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import { packStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import sites from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };
import { siteEvidenceErrors } from "./release/evidence.ts";
import { noticeText, type NoticeSources } from "./release/notices.ts";
import { RUST_STANDARD_NOTICE, siteNoticeErrors } from "./release/laws.ts";
import { verifyRasterRelease, verifyRasterSmoke } from "./raster-release-browser.ts";
import { retainRasterProof } from "./raster-proof-retention.ts";

const [distribution, checkout, ...rest] = process.argv.slice(2);
if (!distribution || !checkout || rest.length) throw new Error("Provide the Raster release distribution and Pages checkout");

const workspace = fileURLToPath(new URL("../../../../../../../../", import.meta.url));
const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));
const materials: Pick<NoticeSources, "inventory" | "sysroot" | "typst"> = JSON.parse(await readFile(join(generated, "raster-release-inventory.json"), "utf8"));
const site = sites.raster;
assert.equal((await readFile(join(resolve(checkout), "CNAME"), "utf8")).trim(), site.host);
const readmePath = join(resolve(checkout), "README.md");
const readme = await readFile(readmePath, "utf8");
const { url, licence } = materials.inventory.source;
const sourceLink = `[Source code (${licence})](${url})`;
const releaseReadme = readme.includes(sourceLink) ? readme : `${readme.trimEnd()}\n\n${sourceLink}\n`;
await mkdir(generated, { recursive: true });

const generatedReal = await realpath(generated);
const ticketReal = await realpath(fileURLToPath(new URL("../", import.meta.url)));
assert.equal(generatedReal, join(ticketReal, "🗑️generated"), "Generated output must stay inside the ticket");
assert.ok(generatedReal.startsWith(ticketReal + sep));

const work = await mkdtemp(join(generated, "r-"));
const packed = join(work, "p"), candidate = join(work, "c");
const controller = new AbortController();
const stop = () => controller.abort(new Error("Raster release staging cancelled"));
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
try {
  const image = await readFile(join(workspace, site.image));
  const signal = controller.signal;
  const report = (label: string, done: number, total: number) => {
    if (done % 100 === 0 || done === total) console.log(`${label} ${done}/${total}`);
  };
  await packStaticSite({
    source: resolve(distribution), out: packed, signal,
    progress: ({ done, total }) => report("Pack", done, total),
  });
  await copyFile(join(workspace, "LICENSE.md"), join(packed, "LICENSE.md"));
  const notices = noticeText(packed, { ...materials, app: workspace, packages: [...site.packages] });
  await writeFile(join(packed, "NOTICE.txt"), notices);
  await copyFile(join(materials.sysroot, "share", "doc", "rust", "COPYRIGHT-library.html"), join(packed, RUST_STANDARD_NOTICE));
  await mkdir(join(candidate, ".git"), { recursive: true });
  await writeFile(join(candidate, "CNAME"), `${site.host}\n`);
  const publication = { source: packed, site, image, signal, forbiddenWords: [userInfo().username] };
  const verified = await publishStaticSite({ ...publication, target: candidate, progress: ({ phase, done, total }) => report(phase, done, total) });
  await writeFile(join(candidate, "README.md"), releaseReadme);
  assert.deepEqual(siteNoticeErrors(candidate, materials.inventory), [], "Release license inventory");
  assert.deepEqual(siteEvidenceErrors(candidate), [], "Release Wasm provenance");
  await verifyRasterSmoke(candidate, signal);
  const proof = await retainRasterProof(candidate, generatedReal);
  console.log("Runnable Raster proof retained at " + proof + "; full release acceptance continues.");
  await verifyRasterRelease(proof, signal);
  const staged = await publishStaticSite({ ...publication, target: resolve(checkout), verifiedPreview: verified, progress: ({ phase, done, total }) => report(phase, done, total) });
  assert.deepEqual(staged, verified);
  const liveReadme = await readFile(readmePath, "utf8");
  if (!liveReadme.includes(sourceLink)) await appendFile(readmePath, `\n${liveReadme.endsWith("\n") ? "" : "\n"}${sourceLink}\n`);
  console.log(`Staged the verified ${site.host} release with ${staged.files.length} files in ${resolve(checkout)}`);
} finally {
  process.removeListener("SIGINT", stop);
  process.removeListener("SIGTERM", stop);
  await rm(work, { recursive: true, force: true });
}
