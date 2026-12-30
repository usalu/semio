/** ✍️ Re-describes committed component descriptors from release bytes, in order. Dry run unless `--go`.
 * `bun release-redescribe.ts [--all | <plugin-id>…] [--minimum-free-gib=45] [--go]`
 * A named selection skips the whole-catalog channel gate, which stays red while any other pair is stale.
 * @see ./release-plan-2026-12-23.md */
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statfsSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const args = process.argv.slice(2), go = args.includes("--go");
const floorGib = Number(args.find(value => value.startsWith("--minimum-free-gib="))?.split("=")[1] ?? 45);
const named = args.filter(value => !value.startsWith("--"));
const selection = named.length ? named : ["--all"];
const pin = Number(/APP_CHANNEL_VERSION = (\d+)/u.exec(readFileSync(join(root, "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts"), "utf8"))![1]);

function pairs(directory: string, found: string[] = []): string[] {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (!entry.isDirectory() || ["node_modules", "target", "dist"].includes(entry.name)) continue;
    const path = join(directory, entry.name);
    if (entry.name === "🧩️component" && existsSync(join(path, "🔣️.json"))) found.push(join(path, "🔣️.json"));
    pairs(path, found);
  }
  return found;
}

const stale = (): number => ["🌎️hub", "✏️s"].flatMap(base => pairs(join(root, base))).filter(path => {
  const channel = JSON.parse(readFileSync(path, "utf8")).executionProtocol?.appChannelVersion;
  return channel !== undefined && channel !== pin;
}).length;
const freeGib = (): number => { const volume = statfsSync(root); return (volume.bavail * volume.bsize) / 2 ** 30; };

const all: { title: string; needs: string; command: string[] }[] = [
  {
    title: "describe from release bytes",
    needs: "current sources and locks, network for crates not yet downloaded; its graph prerequisites (describe and transpile tools, browser support, flow graph-generate, stdio composition-prepare and catalog definition)",
    command: ["repo", "run", "workspace:components", "--configuration=release", "--", "describe", ...selection, "--profile", "release"],
  },
  {
    title: "gate every committed pair against the channel pin",
    needs: "the pairs written by step 1; fails while any published descriptor, selected or not, is stale",
    command: ["repo", "run", "@semio-tech/framework-os-dev:channel-version-descriptors-check"],
  },
  {
    title: "regenerate the catalog",
    needs: "the steps before it green",
    command: ["repo", "run", "@semio-tech/s-dev-composition:generate"],
  },
];
const steps = named.length ? all.filter((_, index) => index !== 1) : all;

console.log(`selection ${selection.join(" ")} | channel pin ${pin} | stale pairs ${stale()} | free ${freeGib().toFixed(1)} GiB (wanted ${floorGib})`);
for (const [index, step] of steps.entries()) console.log(`${index + 1}. ${step.title}\n   needs: ${step.needs}\n   ${step.command.join(" ")}`);
if (!go) console.log("dry run: nothing was started; add --go");
else if (freeGib() < floorGib) { console.error(`refused: ${freeGib().toFixed(1)} GiB free, ${floorGib} wanted`); process.exit(2); }
else for (const [index, step] of steps.entries()) {
  console.log(`== step ${index + 1}: ${step.title}`);
  const done = spawnSync(step.command[0]!, step.command.slice(1), { cwd: root, stdio: "inherit", env: { ...process.env, SEMIO_BUILD_MODE: "release" } });
  if (done.status !== 0) { console.error(`step ${index + 1} ended with ${done.status ?? done.signal}; nothing further started`); process.exit(done.status ?? 1); }
  if (index === 0) console.log(`stale pairs now ${stale()}`);
}
