/** 🧰️ Resumes the official Lowpoly release once its Store backbone module paths are present. */
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

const ticket = import.meta.dir;
const root = resolve(ticket, "../../../../../../..");
const backbone = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone");
const started = Date.now();
let previous = "";
for (;;) {
  const declarations = readFileSync(join(backbone, "🦀️.rs"), "utf8").matchAll(/#\[path\s*=\s*"([^"]+)"\]\s*(?:pub\s+)?mod\s+\w+\s*;/gu);
  const absent = [...declarations].map(match => match[1]!).filter(path => !existsSync(join(backbone, path)) || !statSync(join(backbone, path)).isFile());
  if (!absent.length) break;
  const notice = absent.join(", ");
  if (notice !== previous) {
    console.log("Awaiting authored Store modules " + notice);
    previous = notice;
  }
  if (Date.now() - started > 3 * 60 * 60 * 1000) throw new Error("The shared Store source did not become ready within the watch window");
  await Bun.sleep(10_000);
}
const env = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_BUILD_TOOL: "semio", SEMIO_BUILD_MODE: "release", CARGO_BUILD_JOBS: "1" };
delete env.SEMIO_HOST_CAPACITY;
delete env.SEMIO_RUN_ID;
delete env.SEMIO_RUN_DIRECTORY;
const runArguments = ["capacity", "run", "--memory=1792", "--", "repo", "./📜️script.ts", "components", "describe", "lowpoly", "--profile", "release", "--facet", "browser", "--snapshot-sources"];
const release = Bun.spawn(["repo", ...runArguments], { cwd: root, env, stdin: "ignore", stdout: "inherit", stderr: "inherit" });
const forward = () => release.kill("SIGTERM");
process.once("SIGTERM", forward);
const code = await release.exited;
process.off("SIGTERM", forward);
if (code !== 0) throw new Error("Canonical Lowpoly component build exited " + code);
const runDirectory = join(root, ".cache/f/runs");
const prefix = new RegExp(`^\\d{8}T\\d{9}Z-${release.pid}-[a-z0-9]+$`, "u");
const delivered = readdirSync(runDirectory).filter(id => prefix.test(id)).find(id => {
  const receipt = join(runDirectory, id, "run.json");
  if (!existsSync(receipt)) return false;
  const value = JSON.parse(readFileSync(receipt, "utf8"));
  return value.id === id && value.startedAtMs >= started && value.state === "finished" && value.exitCode === 0 &&
    value.command.endsWith("components describe lowpoly --profile release --facet browser --snapshot-sources");
});
if (delivered === undefined) throw new Error("The successful canonical build did not record an attributed run");
const packaged = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", join(ticket, "official-lowpoly-site.ts"), delivered], {
  cwd: root, env, stdin: "ignore", stdout: "inherit", stderr: "inherit",
});
const cancelPackage = () => packaged.kill("SIGTERM");
process.once("SIGTERM", cancelPackage);
const published = await packaged.exited;
process.off("SIGTERM", cancelPackage);
process.exit(published);
