/** 🚚️ Stages a browser-verified canonical Lowpoly release in the user's Pages checkout. */
import * as fs from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";

const ticket = import.meta.dir;
const root = ticket.split("/.🧬semio/")[0]!;
const generated = join(ticket, "🗑️generated");
const [build, browser, lane = "p"] = Bun.argv.slice(2);
if (!/^[a-z]$/u.test(lane)) throw new Error("Invalid release candidate lane");
const site = join(generated, lane);
const destination = "/Users/ueli/Documents/lowpoly.semio-tech.com";
const domain = "lowpoly.semio-tech.com";
const publisher = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts";
const runFile = (id: string) => {
  if (!/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(id)) throw new Error("Missing verified release run ID");
  return join(root, ".cache/f/runs", id, "run.json");
};
const readRun = (id: string) => {
  const value = JSON.parse(fs.readFileSync(runFile(id), "utf8")) as { id: string; pid: number; command: string; startedAtMs: number; state: string; exitCode?: number };
  if (value.id !== id) throw new Error("Release run identity changed");
  return value;
};
if (!build || !browser) throw new Error("Expected canonical package and browser run IDs");
const packageRun = readRun(build);
const browserRun = readRun(browser);
const pair = /stage-example-browser\.ts \d+ official ([A-Za-z0-9-]+)(?: ([a-z]))?$/u.exec(browserRun.command);
const pairedPackage = pair?.[1];
const recordedLane = pair?.[2] ?? "p";
const pairedWhileRunning = () => {
  if (browserRun.state !== "running" || pairedPackage && !build.startsWith(pairedPackage)) return false;
  const processes = Bun.spawnSync(["/bin/ps", "-axo", "ppid=,command="]).stdout.toString().split("\n");
  return processes.some(line => line.trimStart().startsWith(browserRun.pid + " ") && /stage-example-browser\.ts \d+ official /u.test(line) && (line.endsWith(" official " + build + " " + lane) || lane === "p" && line.endsWith(" official " + build)));
};
if (!packageRun.command.includes("official-lowpoly-site.ts ") || ((pairedPackage !== build || recordedLane !== lane) && !pairedWhileRunning())) {
  throw new Error("The coordinated release run and its browser suite do not match");
}
if (fs.realpathSync(destination) !== destination) throw new Error("Unexpected Pages destination");
const env = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_BUILD_TOOL: "semio" };
delete env.SEMIO_RUN_ID;
delete env.SEMIO_RUN_DIRECTORY;
const repo = async (args: string[], capture = false) => {
  const child = Bun.spawn(["repo", ...args], { cwd: root, env, stdin: "ignore", stdout: capture ? "pipe" : "inherit", stderr: "inherit" });
  const forward = () => child.kill("SIGTERM");
  process.on("SIGTERM", forward);
  try {
    const [code, output] = await Promise.all([child.exited, capture ? new Response(child.stdout).text() : ""]);
    if (code !== 0) throw new Error("repo " + args[0] + " exited " + code);
    return output.trim();
  } finally {
    process.off("SIGTERM", forward);
  }
};
const git = async (args: string[]) => {
  const output = await repo(["tools", "exec", "--light", "git", "--", "-C", destination, ...args], true);
  return output.split("\n").filter(line => !/^Run \d{8}T\d{9}Z-\d+-[a-z0-9]+(?::| ended with exit code )/u.test(line)).join("\n").trim();
};
const sha256 = (path: string) => createHash("sha256").update(fs.readFileSync(path)).digest("hex");
const baseline = await git(["rev-parse", "HEAD"]);
const cleanDestination = async () => {
  if (await git(["rev-parse", "HEAD"]) !== baseline || await git(["status", "--porcelain", "--untracked-files=normal"])) {
    throw new Error("The Pages checkout changed while waiting for the release");
  }
};
await cleanDestination();
while (true) {
  const states = [readRun(build), readRun(browser)];
  for (const state of states) if (state.state !== "running" && (state.state !== "finished" || state.exitCode !== 0)) {
    throw new Error("Release prerequisite failed: " + state.id);
  }
  if (states.every(state => state.state === "finished")) break;
  if (Date.now() - packageRun.startedAtMs > 4 * 60 * 60 * 1000) throw new Error("The verified release did not become available within the watch window");
  await Bun.sleep(4000);
}
const receipt = join(site, ".semio-site.json");
const hash = sha256(receipt);
const verifyAcceptance = () => {
  for (const [file, started] of [[lane + "-verified.sha256", packageRun.startedAtMs], [lane + "-browser.sha256", browserRun.startedAtMs]] as const) {
    const path = join(generated, file);
    if (fs.statSync(path).mtimeMs < started || fs.readFileSync(path, "utf8").trim() !== hash) {
      throw new Error("The packaged and browser-verified site receipts differ");
    }
  }
  if (sha256(receipt) !== hash || fs.readFileSync(join(site, "CNAME"), "utf8").trim() !== domain) {
    throw new Error("The accepted candidate changed");
  }
};
verifyAcceptance();
const command = [publisher, "promote", "--candidate", site, "--receipt-sha256", hash, "--destination", destination];
await repo([...command, "--dry-run"]);
await cleanDestination();
verifyAcceptance();
await repo(command);
if (await git(["rev-parse", "HEAD"]) !== baseline || sha256(join(destination, ".semio-site.json")) !== hash ||
    fs.readFileSync(join(destination, "CNAME"), "utf8").trim() !== domain) {
  throw new Error("The staged Pages directory failed its final identity check");
}
fs.writeFileSync(join(generated, lane + "-promoted.sha256"), hash + "\n", { flag: "wx" });
console.log("Staged verified Lowpoly Pages build at " + destination);
