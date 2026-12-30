/** 🌐️ Packages the canonical release guest when its official browser receipt is available. */
import * as fs from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { playgroundReactOutputPath } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📍️output/🟦️.ts";

const ticket = import.meta.dir;
const root = ticket.split("/.🧬semio/")[0]!;
const runId = Bun.argv[2] ?? "";
const lane = Bun.argv[3] ?? "p";
if (!/^[a-z]$/u.test(lane)) throw new Error("Invalid release candidate lane");
if (!/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(runId)) throw new Error("Missing canonical component build run ID");
const runPath = join(root, ".cache/f/runs", runId, "run.json");
const readRun = () => JSON.parse(fs.readFileSync(runPath, "utf8")) as { command: string; id: string; startedAtMs: number; state: string; exitCode?: number };
const run = readRun();
if (run.id !== runId || !run.command.endsWith("components describe lowpoly --profile release --facet browser --snapshot-sources")) {
  throw new Error("Run is not the canonical Lowpoly component build");
}
const moduleDirectory = join(root, ".cache/b/p/m/browser/release/modules/💠️lowpoly");
const receiptPath = join(moduleDirectory, "🧾️receipt.json");
const candidate = join(ticket, "🗑️generated", lane);
const component = "semio_hub_lowpoly_component.core.wasm";
const env = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_BUILD_TOOL: "semio", SEMIO_BUILD_MODE: "release", CARGO_BUILD_JOBS: "1" };
delete env.SEMIO_HOST_CAPACITY;
const action = async (argv: string[], extra: Record<string, string> = {}) => {
  const child = Bun.spawn(["repo", ...argv], { env: { ...env, ...extra }, cwd: root, stdin: "ignore", stdout: "inherit", stderr: "inherit" });
  const forward = () => child.kill("SIGTERM");
  process.on("SIGTERM", forward);
  const code = await child.exited;
  process.off("SIGTERM", forward);
  if (code) throw new Error(`repo ${argv[0]} exited ${code}`);
};
const hash = async (path: string) => {
  const digest = createHash("sha256");
  for await (const chunk of fs.createReadStream(path)) digest.update(chunk);
  return digest.digest("hex");
};
while (readRun().state === "running") {
  if (Date.now() - run.startedAtMs > 3 * 60 * 60 * 1000) throw new Error("The official Lowpoly component did not finish within the watch window");
  await Bun.sleep(4000);
}
const completed = readRun();
if (completed.state !== "finished" || completed.exitCode !== 0) throw new Error("Canonical Lowpoly component build did not succeed: " + runId);
if (fs.statSync(receiptPath).mtimeMs < run.startedAtMs) throw new Error("Canonical component receipt predates the current source capture");
const selected = JSON.parse(fs.readFileSync(receiptPath, "utf8"));
if (selected.pluginId !== "lowpoly" || selected.profile !== "release") throw new Error("Unexpected browser component profile or owner");
const receiptHash = await hash(receiptPath);
const guestHash = await hash(join(moduleDirectory, component));
await action(["./📜️script.ts", "dev", "browser-build", "lowpoly", "release"], { SEMIO_OFFLOAD: "never" });
const output = playgroundReactOutputPath(root, root, { variant: "lowpoly" }, "release");
const bundled = join(output, "🔌️plugin-modules/💠️lowpoly/🧾️receipt.json");
if (!fs.statSync(join(output, "index.html")).isFile() || await hash(bundled) !== receiptHash) {
  throw new Error("The Lowpoly Vite output does not contain the pinned release receipt");
}
if (await hash(receiptPath) !== receiptHash || await hash(join(moduleDirectory, component)) !== guestHash) {
  throw new Error("The canonical component changed during browser bundling");
}
const site = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts";
const contribution = "✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly/🧬️schema/🔣️.json";
await action([site, "publish", "--build", output, "--contribution", contribution, "--variants", "lowpoly", "--destination", candidate]);
await action(["tools", "exec", "--light", "bun", "--", join(ticket, "lowpoly-check-pages.ts"), candidate,
  "--surface-sha256=ff1900a3906f43cd467ff0b44515cfc024fdc58309d6ab2df93f9086b07ea918", "--guest-sha256=" + guestHash], { SEMIO_HOST_CAPACITY: "off" });
fs.writeFileSync(join(ticket, "🗑️generated", lane + "-verified.sha256"), await hash(join(candidate, ".semio-site.json")) + "\n");
console.log("Verified canonical Pages candidate " + candidate);
