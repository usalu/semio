/** 🎨️ Requeues the native painted archive once the published Editor journey has made progress. */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const generated = join(ticket, "🗑️generated");
const [runId, reportName] = process.argv.slice(2);
if (!/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/.test(runId ?? "") || !/^[a-z0-9-]+$/.test(reportName ?? "")) {
  throw Error("Expected the browser queue run ID and the first driver output directory");
}
const run = Bun.file(join(root, ".cache/f/runs", runId, "run.json"));
const report = Bun.file(join(generated, reportName, "report.json"));
const deadline = performance.now() + 7200000;
for (;;) {
  const receipt = await run.json().catch(() => undefined);
  const evidence = await report.json().catch(() => undefined);
  if (receipt?.state === "exited" || receipt?.exitCode !== undefined || evidence?.steps?.length || evidence?.complete || evidence?.failure) break;
  if (performance.now() >= deadline) throw Error("Browser receipt stayed pending for two hours");
  await Bun.sleep(3000);
}

const archive = join(generated, "viewer-painted.semio-archive");
if (await Bun.file(archive).exists()) {
  console.log("The painted archive already has a producer artifact");
  process.exit(0);
}
const repo = process.env.SEMIO_LAYOUT_REPO ?? "repo";
const result = Bun.spawn([repo, "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
  "--", "test", "-p", "semio-s-artifact-layout-layout-editor-tests", "--lib",
  "archive::painted_archive::produce_painted_viewer_archive", "--", "--exact"], {
  cwd: root,
  env: { ...process.env, SEMIO_LAYOUT_PAINTED_ARCHIVE: archive },
  stdout: "inherit",
  stderr: "inherit",
});
process.exit(await result.exited);
