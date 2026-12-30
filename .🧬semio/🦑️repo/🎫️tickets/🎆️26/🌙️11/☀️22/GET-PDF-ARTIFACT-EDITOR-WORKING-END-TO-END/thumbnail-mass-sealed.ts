import { join } from "node:path";
import { mkdir, writeFile } from "node:fs/promises";
import { servePagesStatic } from "./serve-pages-static.ts";
import { verifySiteSeal } from "./static-site-seal.mjs";
import { selectThumbnailSite } from "./thumbnail-selection.mjs";

const args = process.argv.slice(2);
if (args.length !== 4) throw Error("Provide candidate, seal filename, capture SHA-256, fresh thumbnail-* output");
const generated = join(import.meta.dir, "🗑️generated");
const selected = await selectThumbnailSite(generated, { candidate: args[0], sealName: args[1], capture: args[2], output: args[3] });
await mkdir(selected.outputPath, { recursive: false });
await writeFile(join(selected.outputPath, "seal-before.json"), JSON.stringify(selected.verified, null, 2));
const server = await servePagesStatic(selected.site);
let status = 1;
try {
  const env = { ...process.env, PDF_PANE_URL: server.url.href, PDF_JOURNEY_OUT: selected.output + "/browser" };
  delete env.PDF_CONNECTED_HUB_URL;
  const child = Bun.spawn(["repo", "capacity", "run", "--memory=1400", "--", process.execPath, join(import.meta.dir, "thumbnail-mass-journey.ts")], {
    env,
    stdout: "inherit", stderr: "inherit"
  });
  status = await child.exited;
} finally {
  server.stop(true);
  await writeFile(join(selected.outputPath, "seal-after.json"), JSON.stringify(await verifySiteSeal(selected.site, selected.capture, selected.seal), null, 2));
}
process.exitCode = status;
