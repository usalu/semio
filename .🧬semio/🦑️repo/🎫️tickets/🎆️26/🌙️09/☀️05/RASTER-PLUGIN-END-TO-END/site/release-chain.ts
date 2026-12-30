/** 🔗️ Runs the Raster release from the built component to a proven site, stage by stage, stopping at the first failure.
 * repo tools exec --light bun -- <this file> --inventory-source=<native build snapshot> [--descriptor-source=<emitter output>] [--engines-source=<engine checkout>] [--engine-packages=<packaged engines>] [--component-source=<retained digest>] [--from=<stage>] [--to=<stage>] [--pages=<absolute Pages checkout>] [--baseline=<absolute receipt>] [--light]
 * Stages: link, component, inventory, catalog, session, artifacts, vite, proof, release. `proof` reads site metadata. `release` stages into the named Pages checkout only after browser and evidence gates, and runs when named by --to. */
import { appendFileSync, closeSync, cpSync, existsSync, mkdirSync, openSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { cp } from "node:fs/promises";
import { homedir } from "node:os";
import { join, relative, resolve } from "node:path";
import { rasterChainPagesArgs } from "./raster-stage-flow.ts";
import { rasterReleaseInventoryArgsV1 } from "./release/engine-evidence.ts";
import { copyRasterBrowserSupportV1 } from "./release/module-copy.ts";

const ticket = resolve(import.meta.dirname, ".."), workspace = resolve(ticket, "../../../../../../..");
const site = join(ticket, "site"), logs = join(ticket, "🗑️generated", "chain");
const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const module = join(workspace, ".cache/b/p/m/browser/release/modules/🖨️raster");
const catalog = join(workspace, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const distribution = join(workspace, os, "🧑‍💻dev/📤️distribution/release");
const option = (name: string) => process.argv.find((value) => value.startsWith(`--${name}=`))?.slice(name.length + 3);
const pages = option("pages"), baseline = option("baseline");
const root = option("root");
if (root && resolve(root) !== workspace) {
  const tree = resolve(root), script = join(tree, relative(workspace, import.meta.path));
  if (!existsSync(script)) throw new Error(`Prepare the tree first with bundle-tree.ts: ${script} is absent`);
  const child = Bun.spawn([process.execPath, script, ...process.argv.slice(2).filter((value) => !value.startsWith("--root="))], { cwd: tree, stdout: "inherit", stderr: "inherit", env: { ...process.env, RASTER_LIVE_WORKSPACE: workspace } });
  process.exit(await child.exited);
}
const live = process.env.RASTER_LIVE_WORKSPACE ?? workspace;
/** 🌳️ The launcher of this machine serves only the live checkout, so a bundle tree runs its scripts on the runtime directly. */
const native = live !== workspace;
const light = process.argv.includes("--light");
const environment: Record<string, string | undefined> = { ...process.env, SEMIO_LAND_CACHE: join(homedir(), ".l", "raster"), SEMIO_LANGUAGE: "en", SEMIO_BUILD_MODE: "release", S_DATA_DIR: "/semio", SITE_PLUGIN_CATALOG: catalog };
delete environment.SEMIO_RASTER_SITE_TASK_MEGABYTES;
mkdirSync(logs, { recursive: true });

async function run(stage: string, command: string[], extra: Record<string, string> = {}, cwd = workspace): Promise<void> {
  const file = join(logs, `${stage}.log`);
  appendFileSync(file, `\n$ ${command.join(" ")}\n`);
  const sink = openSync(file, "a");
  const child = Bun.spawn(command, { cwd, env: { ...environment, ...extra }, stdout: sink, stderr: sink });
  const beat = setInterval(() => console.log(`  ${stage} still running; log ${file}`), 30_000);
  const status = await child.exited;
  clearInterval(beat);
  closeSync(sink);
  if (status !== 0) throw new Error(`exit ${status}\n${readFileSync(file, "utf8").split("\n").filter((line) => !line.startsWith("[script]")).slice(-40).join("\n")}\nlog: ${file}`);
}
const bun = (...args: string[]) => (native ? [process.execPath, ...args] : ["repo", "tools", "exec", "--light", "bun", "--", ...args]);
const launch = (script: string, ...args: string[]) => [native ? process.execPath : "repo", join(site, "launch.ts"), workspace, script, ...args];
const staging = (stage: "proof" | "release", memory: number) => {
  const command = [join(site, "stage-raster-pages.ts"), ...rasterChainPagesArgs(stage, distribution, pages, baseline)];
  return light && stage === "proof" ? bun(...command) : [
    "repo", "capacity", "run", `--memory=${memory}`, "--cpu=1", "--",
    "repo", "tools", "exec", "--light", "bun", "--", ...command,
  ];
};

const stages: Record<string, () => Promise<void>> = {
  link: async () => {
    const dev = join(workspace, os, "🧑‍💻dev");
    const fixes: [string, string][] = [
      [join(dev, "🏗️builder/🌐️vite/📦️release.ts"), "const sessionRoot = playgroundSessionsRootV1("],
      [join(dev, "🏗️builder/🌐️vite/📦️release.ts"), "⚙️engine/🧭️omission/🌐️vite/🟦️.ts"],
      [join(workspace, "✏️s/🧑‍💻dev/🎭️variants/🖨️raster/🏗️builder/🌐️vite/🟦️.ts"), "referencedAssets: true"],
    ];
    const lost = fixes.filter(([file, text]) => !readFileSync(file, "utf8").includes(text));
    if (readFileSync(join(dev, "⚙️engine/🧭️omission/🟦️.ts"), "utf8").includes('from "node:')) lost.push(["omission", "browser-safe root module"]);
    if (lost.length) throw new Error(`Release fixes are no longer in the tree: ${lost.map((row) => row.join(": ")).join("; ")}`);
    await run("link", bun(join(site, "link-distribution.ts")));
    if (existsSync(join(workspace, ".cache/b/p/m/browser/release/modules/🧵️shard"))) await run("link", bun(join(site, "shard-current.ts"), workspace));
  },
  component: async () => {
    if (live !== workspace) {
      const built = join(live, ".cache/b/p/m/browser/release/modules/🖨️raster"), owner = "🌎️hub/🧩️compositions/🖨️raster/🧩️component";
      if (existsSync(built)) {
        rmSync(module, { recursive: true, force: true });
        await run("component", ["cp", "-c", "-R", built, module]);
        await run("component", ["chmod", "-R", "u+w", module]);
        const descriptorSource = option("descriptor-source");
        const ownerNames = readdirSync(join(live, owner)).filter((entry) => /descriptor|\.semio$|\.json$/u.test(entry));
        for (const name of ownerNames) {
          const emitted = name === "🔣️.json" || name === "🛂️.descriptor.semio";
          const from = emitted && descriptorSource ? resolve(descriptorSource) : join(live, owner);
          await run("component", ["cp", "-c", join(from, name), join(workspace, owner, name)]);
        }
      }
    }
    const needed = ["🔣️.json", "🌉️bridge.js", "🛂️.descriptor.semio", "🧾️receipt.json", "🧾️transpile.json", "semio_hub_raster_component.js"];
    const missing = needed.filter((name) => !existsSync(join(module, name)));
    if (missing.length || !readdirSync(module).some((name) => name.includes(".core"))) throw new Error(`Component is incomplete in ${module}: missing ${missing.join(", ") || "core modules"}`);
    if (JSON.parse(readFileSync(join(module, "🧾️receipt.json"), "utf8")).profile !== "release") throw new Error("Component receipt is not a release");
    await run("component", bun(join(ticket, "raster-descriptor-preflight.ts"), module, "🌎️hub/🧩️compositions/🖨️raster/🧩️component"));
  },
  inventory: async () => {
    const source = option("inventory-source");
    if (!source || !existsSync(join(source, "🌎️hub/Cargo.lock"))) throw new Error("Name the native build's source snapshot with --inventory-source=<dir>");
    const inventory = join(relative(workspace, ticket), "🗑️generated", "raster-release-inventory.json");
    await run("inventory", ["repo", "tools", "exec", "--light", "bun", "--", join(live, relative(workspace, site), "raster-release-inventory.ts"), source, option("engines-source") ?? live, `--component-module=${module}`], {}, live);
    if (native) cpSync(join(live, inventory), join(workspace, inventory));
  },
  catalog: async () => {
    await run("catalog", launch("✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts", "generate"), { SEMIO_RASTER_SITE_TASK_MEGABYTES: "768" });
    if (!JSON.parse(readFileSync(join(catalog, "🎠️playgrounds.json"), "utf8")).some((row: { variant: string }) => row.variant === "raster")) throw new Error(`The catalog withheld raster; see ${join(catalog, "🩺️diagnostics.json")}`);
  },
  session: () => run("session", launch(`${os}/🔌️plugin/📇️registry/📜️script.ts`, "session", "raster"), { SEMIO_RASTER_SITE_TASK_MEGABYTES: "768" }),
  artifacts: async () => {
    if (!native) return;
    const cache = ".cache/b/p/m";
    for (const path of ["browser/release/wasm-packages", "browser/release/modules", "infinite", "canvas"]) {
      const target = join(workspace, cache, path);
      mkdirSync(target, { recursive: true });
      const from = path.endsWith("wasm-packages") ? resolve(option("engine-packages") ?? join(live, cache, path)) : join(live, cache, path);
      if (path === "browser/release/modules") await copyRasterBrowserSupportV1(from, target, "🖨️raster");
      else await cp(from, target, { recursive: true });
    }
    await run("artifacts", bun(join(site, "shard-regenerate.ts"), workspace));
    await run("artifacts", bun(join(site, "shard-current.ts"), workspace));
  },
  vite: async () => {
    const unchanged = () => run("vite", bun(join(site, "source-parity.ts"), "-", `--check=${join(site, "raster-interface-digest.json")}`));
    rmSync(join(logs, "bundle-written"), { force: true });
    await unchanged();
    const provenance = join(logs, "raster-provenance.json");
    if (selected.includes("release")) {
      const source = option("inventory-source");
      if (!source) throw new Error("Release needs --inventory-source before the interface is bundled");
      await run("vite", bun(join(site, "source-parity.ts"), resolve(source), `--provenance=${provenance}`));
    }
    rmSync(distribution, { recursive: true, force: true });
    if (native) {
      await run("vite", ["repo", "capacity", "run", "--memory=3072", "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", "--smol", join(site, "vite-direct.ts"), workspace, "--node"], { GOMAXPROCS: "1", GOMEMLIMIT: "192MiB" }, live);
    } else {
      await run("vite", launch(`${os}/🧑‍💻dev/🚚️distribution/📜️script.ts`, "build", "raster", "react", "release"));
    }
    await unchanged();
    if (selected.includes("release")) cpSync(provenance, join(live, relative(workspace, ticket), "🗑️generated/raster-provenance.json"));
    writeFileSync(join(logs, "bundle-written"), new Date().toISOString());
  },
  proof: () => run("proof", staging("proof", 2048), {}, live),
  release: async () => {
    const source = option("inventory-source");
    const engines = option("engines-source") ?? live;
    if (!source || !existsSync(join(source, "🌎️hub/Cargo.lock")) || resolve(engines) !== resolve(live)) throw new Error("Release needs the retained --inventory-source and live engine checkout; use the managed integrated route");
    const args = rasterReleaseInventoryArgsV1(option("component-source"), source, engines, join(distribution, "🔌️plugin-modules", "🖨️raster"), distribution, resolve(option("engine-packages") ?? join(live, ".cache/b/p/m/browser/release/wasm-packages")));
    await run("inventory", ["repo", "tools", "exec", "--light", "bun", "--", join(live, relative(workspace, site), "raster-release-inventory.ts"), ...args], {}, live);
    if (native) cpSync(join(live, relative(workspace, ticket), "🗑️generated/raster-release-inventory.json"), join(ticket, "🗑️generated/raster-release-inventory.json"));
    await run("release", staging("release", 3072), {}, live);
  },
};

const names = Object.keys(stages);
const from = names.indexOf(option("from") ?? "link"), to = names.indexOf(option("to") ?? "proof");
if (from < 0 || to < from) throw new Error(`--from and --to take one of ${names.join(", ")}, in this order`);
const selected = names.slice(from, to + 1);
if (selected.includes("proof") || selected.includes("release")) {
  const [, checkout] = rasterChainPagesArgs(selected.includes("release") ? "release" : "proof", distribution, pages, baseline);
  if (!existsSync(join(checkout!, "CNAME")) || !existsSync(join(checkout!, "README.md"))) throw new Error("Pages checkout requires CNAME and README.md");
}
for (const name of selected) {
  const started = Date.now();
  console.log(`▶ ${name} ${new Date(started).toISOString()}`);
  let failure: unknown;
  try { await stages[name]!(); } catch (error) { failure = error; }
  const seconds = Math.round((Date.now() - started) / 100) / 10;
  appendFileSync(join(logs, "timings.jsonl"), `${JSON.stringify({ stage: name, started: new Date(started).toISOString(), seconds, passed: failure === undefined })}\n`);
  if (failure !== undefined) {
    console.error(`✖ stage ${name} failed after ${seconds} s\n${failure instanceof Error ? failure.message : String(failure)}`);
    process.exit(1);
  }
  console.log(`✔ ${name} ${seconds} s`);
}
