/** 🛫️ Builds a new Lowpoly release after the current package releases the shared output lane. */
import { join } from "node:path";

const ticket = import.meta.dir;
const root = ticket.split("/.🧬semio/")[0]!;
const script = (name: string) => join(ticket, name).slice(root.length + 1);
const generated = join(ticket, "🗑️generated");
const [previous, lane] = Bun.argv.slice(2);
if (!previous || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(previous) || !lane || !/^[a-z]$/u.test(lane)) {
  throw new Error("Expected the preceding package run ID and a new release lane");
}
const runFile = (id: string) => Bun.file(join(root, ".cache/f/runs", id, "run.json"));
async function readRun(id: string) {
  const value = await runFile(id).json() as { id: string; command: string; state: string; startedAtMs: number };
  if (value.id !== id) throw new Error("Unexpected release run identity");
  return value;
}
const oldPackage = await readRun(previous);
if (!oldPackage.command.includes("official-lowpoly-site.ts ")) throw new Error("The preceding run does not own the Lowpoly package lane");
if (await Bun.file(join(generated, lane, ".semio-site.json")).exists()) throw new Error("The new release lane already contains a site");

const env: Record<string, string | undefined> = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_BUILD_TOOL: "semio", SEMIO_BUILD_MODE: "release", CARGO_BUILD_JOBS: "1" };
delete env.SEMIO_HOST_CAPACITY;
delete env.SEMIO_RUN_ID;
delete env.SEMIO_RUN_DIRECTORY;

const children = new Set<Bun.Subprocess>();
let cancelled = false;
const stop = () => {
  cancelled = true;
  for (const child of children) child.kill("SIGTERM");
};
process.on("SIGTERM", stop);
process.on("SIGINT", stop);

async function launch(name: string, args: string[], light = false) {
  if (cancelled) throw new Error("Release pipeline cancelled");
  const run = Promise.withResolvers<string>();
  const child = Bun.spawn(["repo", ...args], { cwd: root, env: light ? { ...env, SEMIO_HOST_CAPACITY: "off" } : env, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
  children.add(child);
  const observe = async (stream: ReadableStream<Uint8Array>) => {
    let extra = "";
    for await (const chunk of stream.pipeThrough(new TextDecoderStream())) {
      const lines = (extra + chunk).split("\n");
      extra = lines.pop() ?? "";
      for (const line of lines) {
        const match = /^Run (\d{8}T\d{9}Z-\d+-[a-z0-9]+): output and log/u.exec(line);
        if (match) run.resolve(match[1]!);
        if (/^Run |^Verified canonical |^Staged verified |error:/u.test(line)) console.log(name, line.slice(0, 500));
      }
    }
  };
  const completion = Promise.all([child.exited, observe(child.stdout), observe(child.stderr)]).then(([code]) => {
    run.reject(new Error(name + " ended before reporting its run ID"));
    children.delete(child);
    return code;
  }, error => {
    run.reject(error);
    child.kill("SIGTERM");
    children.delete(child);
    return 1;
  });
  const id = await run.promise;
  console.log(name, id);
  return { id, completion };
}

console.log("Waiting for release package", previous);
while ((await readRun(previous)).state === "running") {
  if (cancelled) throw new Error("Release pipeline cancelled");
  if (Date.now() - oldPackage.startedAtMs > 4 * 60 * 60 * 1000) throw new Error("The preceding package still owns the release output lane");
  await Bun.sleep(4000);
}
const build = await launch("component", ["capacity", "run", "--memory=1792", "--", "repo", "./📜️script.ts", "components", "describe", "lowpoly", "--profile", "release", "--facet", "browser", "--snapshot-sources"]);
const component = await readRun(build.id);
const packageRun = await launch("package", ["tools", "exec", "--light", "bun", "--", script("official-lowpoly-site.ts"), build.id, lane], true);
const browser = await launch("browser", ["tools", "exec", "--light", "bun", "--", script("stage-example-browser.ts"), String(component.startedAtMs), "official", packageRun.id, lane], true);
const promotion = await launch("promotion", ["tools", "exec", "--light", "bun", "--", script("promote-verified-lowpoly.ts"), packageRun.id, browser.id, lane], true);
await Bun.write(join(generated, lane + "-runs.json"), JSON.stringify({ build: build.id, package: packageRun.id, browser: browser.id, promotion: promotion.id }, null, 2) + "\n");
const results = await Promise.all([build.completion, packageRun.completion, browser.completion, promotion.completion]);
if (results.some(code => code !== 0)) throw new Error("Release pipeline exited with " + results.join(", "));
