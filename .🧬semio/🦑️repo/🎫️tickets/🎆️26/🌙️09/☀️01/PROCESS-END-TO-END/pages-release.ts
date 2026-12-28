import { strict as assert } from "node:assert";
import { mkdir, mkdtemp, readFile, realpath, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { admitStaticSiteV1, publishStaticSite, type StaticSiteReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import { verifyStaticSiteInputs } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🟦️.ts";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };
import { runProcessPagesSmoke } from "./🧪️pages-smoke.ts";
import { verifyPagesPublication } from "./browser-pages-receipt.ts";
import { preservePagesNotice } from "./notice-preservation.ts";
import { selectDeferredWorkshopPart } from "./pages-deferred-policy.ts";

const { values, positionals: [distribution, products, checkout, ...extra] } = parseArgs({
  args: process.argv.slice(2), allowPositionals: true, options: { baseline: { type: "string" }, apply: { type: "boolean" } },
});
assert.ok(distribution && products && checkout && !extra.length,
  "Pass the current Release distribution, same-cut products root and Pages checkout, plus optional --baseline and --apply");
const [source, cut, target] = await Promise.all([realpath(distribution), realpath(products), realpath(checkout)]);
const site = admitStaticSiteV1(sites.process);
const baseline: StaticSiteReceipt | undefined = values.baseline ? JSON.parse(await readFile(values.baseline, "utf8")) : undefined;
const signalController = new AbortController();
const cancel = () => signalController.abort(Error("Release staging cancelled"));
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
const signal = signalController.signal;
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "s"));
const packed = join(folder, "p");

try {
  await verifyStaticSiteInputs(source, site.requiredFiles, signal, site.requiredApps);
  const manifest = await packStaticSite({
    source, sourceArtifactOwner: "os-dev:process3d:react", out: packed,
    documentStorage: site.documentStorage, startupRoots: site.startupRoots,
    onDemandRoots: site.onDemandRoots, versioned: site.versioned, signal,
    progress: ({ done, total }) => { if (done === total || done % 50 === 0) console.log("Pack "+done+"/"+total); },
  });
  await preservePagesNotice(packed, target, site.host, baseline);
  const optionalParts = new Map(manifest.files.filter(file => file.load === "on-demand")
    .flatMap(file => file.parts).map(part => [part.path, part.bytes]));
  const startupParts = new Set(manifest.files.filter(file => file.load === "startup").flatMap(file => file.parts).map(part => part.path));
  const deferredPaths = new Set([...optionalParts.keys()].filter(path => !startupParts.has(path)));
  const failurePart = selectDeferredWorkshopPart(manifest.files);
  const optionalBytes = [...deferredPaths].reduce((sum, path) => sum + optionalParts.get(path)!, 0);
  console.log("Optional split core bytes "+optionalBytes);
  const image = await readFile(resolve(site.image));
  const options = { source: packed, target, site, image, baseline, signal };
  const verifiedPreview = await publishStaticSite({
    ...options, dryRun: true,
    inspectPreview: async staged => {
      let lastReport = 0;
      await verifyPagesPublication(cut, staged, { signal, progress: row => {
        if (row.bytes === row.total || Date.now() - lastReport >= 250) {
          console.log("Verify "+row.component+" "+row.core+" "+row.bytes+"/"+row.total);
          lastReport = Date.now();
        }
      } });
      await runProcessPagesSmoke(staged, {
        PROCESS_SMOKE_PRODUCT: "1",
        PROCESS_SMOKE_KEYBOARD: "1",
        PROCESS_SMOKE_ARCHIVE: "1",
        PROCESS_SMOKE_WORKSHOP: "1",
        PROCESS_SMOKE_TOUCH_PLACEMENT: "1",
        PROCESS_SMOKE_WORKSHOP_INSTALL: "1",
        PROCESS_SMOKE_VERIFY_EXTENSIONS: "1",
      }, signal, deferredPaths, failurePart);
    },
  });
  if (values.apply) {
    await publishStaticSite({ ...options, verifiedPreview: { scope: "publication", receipt: verifiedPreview } });
    console.log("Staged verified Process Release in "+target);
  } else console.log("Verified Process Release publication plan for "+target);
} finally {
  process.removeListener("SIGINT", cancel);
  process.removeListener("SIGTERM", cancel);
  await rm(folder, { recursive: true, force: true });
}
