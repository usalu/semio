import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { delimiter, isAbsolute, join, relative, resolve } from "node:path";
import { dependencyHealContractV1, dependencyHealPlanV1, inspectDependencyTreeV1, lockedDependencyBootstrapPlanV1 } from "../🟨️.mjs";

const stamps = () => JSON.parse(readFileSync(new URL("../../../../🎛️commands/🗂️registry/🥾️provision/🧷️stamp/🔣️.json", import.meta.url), "utf8"));
const manager = () => JSON.parse(readFileSync(new URL("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🍞️bun/🔣️.json", import.meta.url), "utf8"));

/** 💬️ One message in the chosen language, or in every offered language when none is chosen (`SEMIO_LANGUAGE`, `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`; no default language). */
export function dependencyHealTextV1(environment, key, values = {}) {
  const contract = dependencyHealContractV1, wanted = ["SEMIO_LANGUAGE", "LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"].flatMap((name) => (environment[name] ?? "").split(":")).map((value) => value.slice(0, 2).toLowerCase()).find((value) => contract.languages.includes(value));
  return (wanted === undefined ? contract.languages : [wanted]).map((language) => Object.entries(values).reduce((text, [name, value]) => text.replaceAll(`{${name}}`, String(value)), contract.messages[key][language])).join(" / ");
}

const reasonOf = (environment, seen) => {
  const row = seen.packages.find((entry) => entry.state === "missing" || entry.state === "version");
  return row === undefined ? "-" : dependencyHealTextV1(environment, "reasonPackage", { name: row.name, locked: row.locked, state: dependencyHealTextV1(environment, row.state === "missing" ? "stateMissing" : "stateVersion", { installed: row.installed }) });
};

/** 🔧️ The arguments of the key package install, taken from the bun manager's own `sync` operation and recipe (lifecycle policy, linker, backend, cache) without the lockfile freeze: the bootstrap directory pins exact versions instead. */
export function dependencyHealArgumentsV1(environment, platform = process.platform) {
  const { recipe, operations } = manager(), cache = environment.BUN_INSTALL_CACHE_DIR, values = { lifecycle: recipe.lifecycle, linker: recipe.linker, backend: recipe.backends[platform] ?? "copyfile", cache }, template = operations.sync.arguments, rows = [];
  for (let index = 0; index < template.length; index++) {
    if (template[index] === "--frozen-lockfile") continue;
    if (template[index] === "--cache-dir" && cache === undefined) { index++; continue; }
    rows.push(Object.entries(values).reduce((text, [name, value]) => text.replaceAll(`{${name}}`, String(value)), template[index]));
  }
  return rows;
}

const alive = (pid) => { try { process.kill(pid, 0); return true; } catch (error) { return error.code === "EPERM"; } };
const pause = (milliseconds, signal) => new Promise((accept) => { const timer = setTimeout(accept, milliseconds); signal?.addEventListener("abort", () => { clearTimeout(timer); accept(); }, { once: true }); });
const failure = (environment, key, values, code) => Object.assign(new Error(dependencyHealTextV1(environment, key, values)), { code });

async function acquire(base, environment, write, signal, now) {
  const { lock } = dependencyHealContractV1, parent = join(base, ...lock.directory), directory = join(parent, lock.name), deadline = now() + lock.waitMilliseconds;
  mkdirSync(parent, { recursive: true });
  for (let said = false; ; said = true) {
    signal.throwIfAborted();
    try { mkdirSync(directory); writeFileSync(join(directory, "pid"), String(process.pid)); return () => rmSync(directory, { recursive: true, force: true }); } catch (error) { if (error.code !== "EEXIST") throw error; }
    let holder; try { holder = Number.parseInt(readFileSync(join(directory, "pid"), "utf8"), 10); } catch {}
    if (holder !== undefined && !Number.isNaN(holder) && !alive(holder)) { rmSync(directory, { recursive: true, force: true }); continue; }
    if (now() > deadline) throw failure(environment, "lockTimeout", {}, "timeout");
    if (!said) write(dependencyHealTextV1(environment, "waiting"));
    await pause(lock.pollMilliseconds, signal);
  }
}

/** 🏃️ Runs the install as an owned child: its output goes to stderr (stdout belongs to the command that follows), progress repeats on the declared interval, and cancellation ends its process tree. */
export function runDependencyInstallV1(command, args, cwd, environment, write, signal) {
  return new Promise((accept, reject) => {
    const child = spawn(command, args, { cwd, env: environment, stdio: ["ignore", 2, 2], detached: process.platform !== "win32", windowsHide: true }), started = Date.now();
    const kill = (name) => { if (child.pid === undefined) return; if (process.platform === "win32") spawnSync("taskkill", ["/pid", String(child.pid), "/t", "/f"], { stdio: "ignore", windowsHide: true }); else try { process.kill(-child.pid, name); } catch {} };
    const stop = () => { kill("SIGTERM"); setTimeout(() => kill("SIGKILL"), 5000).unref(); };
    const progress = setInterval(() => write(dependencyHealTextV1(environment, "progress", { seconds: Math.round((Date.now() - started) / 1000) })), dependencyHealContractV1.progressMilliseconds);
    signal.addEventListener("abort", stop, { once: true });
    const done = () => { clearInterval(progress); signal.removeEventListener("abort", stop); };
    child.once("error", (error) => { done(); reject(error); });
    child.once("close", (code) => { done(); if (signal.aborted) reject(failure(environment, "cancelled", {}, "cancelled")); else if (code === 0) accept(); else reject(new Error(`${command} exited with ${code}`)); });
  });
}

/** 🔎️ Reuses only the exact locked bootstrap whose package entrypoints resolve inside their own installed directories. */
function bootstrapOfV1(base,plan,locked){
 if(plan.length===0||!locked&&existsSync(join(base,...dependencyHealContractV1.lock.directory,dependencyHealContractV1.lock.name)))return undefined;
 try{
  const contract=dependencyHealContractV1,directory=join(base,...contract.bootstrap.directory,createHash("sha256").update(plan.join("\n")).digest("hex").slice(0,contract.bootstrap.digestLength)),resolver=createRequire(join(directory,contract.manifestFile));
  const bootstrapRoot=realpathSync(directory),modulesRoot=realpathSync(join(directory,contract.linkDirectory)),within=(parent,child)=>{const path=relative(parent,child);return path!==""&&!path.startsWith("..")&&!isAbsolute(path);};
  if(!within(realpathSync(base),bootstrapRoot)||!within(bootstrapRoot,modulesRoot))return undefined;
  for(const spec of plan){const at=spec.lastIndexOf("@"),name=spec.slice(0,at),version=spec.slice(at+1),packageRoot=realpathSync(join(directory,contract.linkDirectory,name));if(!within(modulesRoot,packageRoot))return undefined;const manifest=JSON.parse(readFileSync(join(packageRoot,contract.manifestFile),"utf8"));if(manifest.name!==name||manifest.version!==version)return undefined;const entry=realpathSync(resolver.resolve(name,{paths:[directory]}));if(!within(packageRoot,entry))return undefined;}
  if(!locked&&existsSync(join(base,...contract.lock.directory,contract.lock.name)))return undefined;
  return directory;
 }catch{return undefined;}
}

/** 🔎️ Reuses a complete bootstrap only while no repair owns its lock. */
export const dependencyHealBootstrapV1=(base,plan)=>bootstrapOfV1(base,plan,false);

/** 📫️ Gives candidate children the entrypoints of the verified locked bootstrap. */
export function dependencyHealChildEnvironmentV1(root, environment) {
  const contract = dependencyHealContractV1;
  if (!existsSync(join(root, ...contract.bootstrap.directory))) return environment;
  const directory = dependencyHealBootstrapV1(root, lockedDependencyBootstrapPlanV1(root));
  if (directory === undefined) return environment;
  const modules = join(directory, contract.linkDirectory);
  return { ...environment, NODE_PATH: [modules, environment.NODE_PATH].filter(Boolean).join(delimiter) };
}

/** 🩹️ Bootstraps the key packages of the sealed front door into a small directory of the control area (never into a storage partition, whose first reservation needs it empty), never creates or retargets any link of the replicated checkout (the front door resolves the key packages from that directory explicitly), voids both stamps and proves each package resolves from it. The normal `dependencies ensure` then installs everything else, runs lifecycle scripts and rebinds. Concurrent repairs wait for one another and cancellation ends the install. */
export async function repairDependencyTreeV1(root, options = {}) {
  const contract = dependencyHealContractV1, environment = options.environment ?? process.env, write = options.write ?? ((text) => process.stderr.write(text + "\n")), now = options.now ?? Date.now, run = options.run ?? runDependencyInstallV1, base = resolve(root);
  const control = new AbortController(), signal = options.signal === undefined ? control.signal : AbortSignal.any([options.signal, control.signal]), abort = () => control.abort();
  process.once("SIGINT", abort); process.once("SIGTERM", abort);
  let release;
  try {
    release = await acquire(base, environment, write, signal, now);
    const seen = inspectDependencyTreeV1(base), plan = dependencyHealPlanV1(seen);
    if (plan.length === 0) return { status: "peer", packages: [] };
    const ready=bootstrapOfV1(base,plan,true);if(ready!==undefined)return {status:"ready",packages:plan,directory:ready};
    write(dependencyHealTextV1(environment, "damaged", { reason: reasonOf(environment, seen) }));
    for (const row of seen.foreign) write(dependencyHealTextV1(environment, "foreign", { link: row.link, root: join(base, ...contract.linkRoot) }));
    if (options.run === undefined && process.versions.bun === undefined) throw failure(environment, "runtime", {}, "runtime");
    const { bootstrap } = contract, directory = join(base, ...bootstrap.directory, createHash("sha256").update(plan.join("\n")).digest("hex").slice(0, bootstrap.digestLength)), args = dependencyHealArgumentsV1(environment), started = now();
    if (!bootstrapOfV1(base,plan,true)) {
      mkdirSync(directory, { recursive: true });
      writeFileSync(join(directory, contract.manifestFile), JSON.stringify({ name: bootstrap.name, private: true, dependencies: Object.fromEntries(plan.map((spec) => [spec.slice(0, spec.lastIndexOf("@")), spec.slice(spec.lastIndexOf("@") + 1)])) }, null, 2) + "\n");
      write(dependencyHealTextV1(environment, "installing", { packages: plan.join(", "), command: ["bun", ...args].join(" "), seconds: contract.progressMilliseconds / 1000 }));
      try { await run(process.execPath, args, directory, environment, write, signal); } catch (error) { throw error.code === "cancelled" ? error : signal.aborted ? failure(environment, "cancelled", {}, "cancelled") : failure(environment, "failed", { reason: error.message }, "failed"); }
      signal.throwIfAborted();
      if (!bootstrapOfV1(base,plan,true)) throw failure(environment, "incomplete", { reason: plan.join(", ") }, "incomplete");
    }
    const stamp = stamps();
    for (const file of [stamp.file, stamp.storeFile]) rmSync(join(base, ...file), { force: true });
    write(dependencyHealTextV1(environment, "healed", { seconds: ((now() - started) / 1000).toFixed(1) }));
    return { status: "healed", packages: plan, directory };
  } finally {
    release?.();
    process.off("SIGINT", abort); process.off("SIGTERM", abort);
  }
}

/** 🧭️ Makes the key packages resolvable from the private bootstrap directory for this process only: a runtime resolver maps exactly those bare specifiers there, so no `node_modules` link of the replicated checkout is ever touched. */
export function registerDependencyHealResolverV1(directory, names, runtime = globalThis.Bun) {
  const resolver = createRequire(join(directory, dependencyHealContractV1.manifestFile)), pattern = new RegExp(`^(?:${names.map((name) => name.replace(/[.*+?^${}()|[\]\\\/]/gu, "\\$&")).join("|")})(?:/|$)`, "u");
  runtime?.plugin({ name: "semio-dependency-heal", setup(build) { build.onResolve({ filter: pattern }, (args) => ({ path: resolver.resolve(args.path, { paths: [directory] }) })); } });
  return pattern;
}
