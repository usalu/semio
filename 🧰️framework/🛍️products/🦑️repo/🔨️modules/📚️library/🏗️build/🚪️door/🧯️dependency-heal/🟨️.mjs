import { existsSync, lstatSync, readdirSync, readFileSync, readlinkSync } from "node:fs";
import { isAbsolute, join, relative, resolve } from "node:path";

/** 🧯️ The closed contract of the dependency self-heal, read from its schema-first data file. */
export const dependencyHealContractV1 = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8"));
const escaped = (text) => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
const lockedVersion = (lock, name) => new RegExp(`^ {4}"${escaped(name)}": \\[\\s*"${escaped(name)}@([^"]+)"`, "mu").exec(lock)?.[1];
/** 🔁️ A missing locked bootstrap package can be repaired without changing captured source. */
export function missingLockedBootstrapV1(root,message){
 const name=/Cannot find (?:module|package) ['"]([^'"]+)['"]/u.exec(message)?.[1];
 if(!name||!dependencyHealContractV1.keyPackages.includes(name))return false;
 try{return lockedVersion(readFileSync(join(root,dependencyHealContractV1.lockFile),"utf8"),name)!==undefined;}catch{return false;}
}
const installedVersion = (modules, name) => { try { return JSON.parse(readFileSync(join(modules, name, dependencyHealContractV1.manifestFile), "utf8")).version; } catch { return undefined; } };
const members = (directory) => { try { const list = JSON.parse(readFileSync(join(directory, dependencyHealContractV1.manifestFile), "utf8")).workspaces; return Array.isArray(list) ? list.filter((entry) => typeof entry === "string" && !/[*?{}[\]!]/u.test(entry)) : []; } catch { return []; } };

function scopeDirectories(base) {
  const contract = dependencyHealContractV1, found = [base], walk = (directory, depth) => {
    if (depth >= contract.scopeDepth) return;
    let rows; try { rows = readdirSync(directory, { withFileTypes: true }); } catch { return; }
    for (const row of rows.sort((left, right) => (left.name < right.name ? -1 : 1))) {
      if (!row.isDirectory() || row.name.startsWith(".") || row.name === contract.linkDirectory) continue;
      const child = join(directory, row.name);
      if (existsSync(join(child, contract.lockFile)) && existsSync(join(child, contract.manifestFile))) found.push(child);
      walk(child, depth + 1);
    }
  };
  walk(base, 0);
  return found;
}

/** 👁️ Compares every managed dependency scope (the root and each directory with its own manifest and lockfile) with reality, never with a stamp: each link target exists and stays inside the link root, and the root's key packages are installed at their locked versions. `cold` means there is nothing to repair (no tree or no lockfile), `damaged` names what is wrong per scope. */
export function inspectDependencyTreeV1(root) {
  const contract = dependencyHealContractV1, base = resolve(root), modules = join(base, contract.linkDirectory), empty = { targets: [], foreign: [], packages: [], scopes: [] };
  let lock;
  try { lstatSync(modules); lock = readFileSync(join(base, contract.lockFile), "utf8"); } catch { return { status: "cold", ...empty }; }
  const confined = join(base, ...contract.linkRoot), targets = [], foreign = [], scopes = [];
  const packages = contract.keyPackages.map((name) => {
    const locked = lockedVersion(lock, name), installed = installedVersion(modules, name);
    return { name, locked, installed, state: locked === undefined ? "unlocked" : installed === undefined ? "missing" : installed === locked ? "ok" : "version" };
  });
  const broken = packages.some((row) => row.state === "missing" || row.state === "version");
  for (const directory of scopeDirectories(base)) {
    const own = directory === base, scopeTargets = [];
    if (!own) try { lstatSync(join(directory, contract.linkDirectory)); } catch { continue; }
    for (const member of [directory, ...members(directory).map((entry) => join(directory, entry))]) {
      const link = join(member, contract.linkDirectory);
      try {
        if (!lstatSync(link).isSymbolicLink()) continue;
        const target = resolve(member, readlinkSync(link)), inside = relative(confined, target);
        if (inside === "" || inside.startsWith("..") || isAbsolute(inside)) foreign.push({ link, target });
        else if (!existsSync(target)) scopeTargets.push({ link, target });
      } catch {}
    }
    targets.push(...scopeTargets);
    scopes.push({ directory, relative: relative(base, directory).replaceAll("\\", "/") || ".", root: own, targets: scopeTargets, damaged: scopeTargets.length > 0 || own && broken });
  }
  return { status: scopes.some((scope) => scope.damaged) ? "damaged" : "ok", targets, foreign, packages, scopes };
}

/** 📋️ What one repair installs: every locked key package of the sealed front door, as `name@version`, exactly when one of them is missing or at another version; everything else the normal `dependencies ensure` repairs once the front door runs. */
export const dependencyHealPlanV1 = (seen) => seen.packages.some((row) => row.state === "missing" || row.state === "version") ? seen.packages.filter((row) => row.locked !== undefined).map((row) => `${row.name}@${row.locked}`) : [];

const lockedKeyPackages = (lock) => dependencyHealContractV1.keyPackages.flatMap((name) => {
  const version = lockedVersion(lock, name);
  return version === undefined ? [] : [name + "@" + version];
});

/** 📌️ Reads the exact locked bootstrap package plan without walking dependency scopes. */
export function lockedDependencyBootstrapPlanV1(root) {
  try { return lockedKeyPackages(readFileSync(join(root, dependencyHealContractV1.lockFile), "utf8")); }
  catch { return []; }
}

/** 🩹️ Makes the sealed front door importable before it imports any installed package: only the key packages are bootstrapped, outside every storage partition. A tree the front door can already import costs one inspection and is left to the normal ensure path. */
export async function healDependencyTreeV1(root, options = {}) {
  const contract = dependencyHealContractV1, environment = options.environment ?? process.env;
  if (environment[contract.bypassVariable] === contract.bypassValue) return { status: "bypassed" };
  const seen = inspectDependencyTreeV1(root);
  if (seen.status === "ok") return { status: "ok" };
  if (typeof options.bootstrapRoot === "string") {
    const live=resolve(options.bootstrapRoot),sameLock=()=>{try{return readFileSync(join(root,contract.lockFile)).equals(readFileSync(join(live,contract.lockFile)));}catch{return false;}};
    if(sameLock()){
      const packages=lockedDependencyBootstrapPlanV1(root);
      options.signal?.throwIfAborted();
      const repair=await import("./🩹️repair/🟨️.mjs");
      options.signal?.throwIfAborted();
      const directory=repair.dependencyHealBootstrapV1(live,packages);
      if(directory!==undefined&&sameLock())return {status:"ready",packages,directory};
    }
  }
  if (seen.status === "cold") return { status: "cold" };
  const plan=dependencyHealPlanV1(seen);if(plan.length===0)return {status:"deferred"};
  options.signal?.throwIfAborted();
  const repair=await import("./🩹️repair/🟨️.mjs"),directory=repair.dependencyHealBootstrapV1(resolve(root),plan);
  options.signal?.throwIfAborted();
  return directory===undefined?repair.repairDependencyTreeV1(root,options):{status:"ready",packages:plan,directory};
}
