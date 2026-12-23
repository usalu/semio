/** 🔍️ The Forms test targets run what this finds, so a new suite or crate cannot be forgotten: every module below a `🧪️tests` folder that imports `test`, `it` or `describe` is a suite, every exported `test…` function of the other ones is run by the functions suite and their other exports must be named by a test module or a script, and every Cargo package must be a workspace member. */
import { readdirSync, readFileSync } from "node:fs";
import { join, relative, sep } from "node:path";

const SKIPPED = new Set(["node_modules", "target", "dist", "🧫️fixtures", "🔮️oracles", "🏭️bridge", "👽️guest", "🗑️generated"]);
const SOURCE = /^(🟦️\.tsx?|📜️script\.ts)$/u;
const REGISTERS = /^\s*import\s*\{[^}'"]*\b(?:test|it|describe)\b[^}'"]*\}\s*from\s*["']/mu;
const EXPORTED = /^export\s+(?:async\s+)?function\s+(\w+)/gmu;
const TEST_FUNCTION = /^test[A-Z0-9]/u;

function files(root: string, directory = root): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return SKIPPED.has(entry.name) ? [] : files(root, path);
    return [relative(root, path).split(sep).join("/")];
  });
}

function testModules(artifact: string) {
  const sources = files(artifact).filter((path) => SOURCE.test(path.split("/").at(-1)!)).sort().map((path) => ({ path, text: readFileSync(join(artifact, path), "utf8") }));
  const tests = sources.filter((source) => source.path.split("/").includes("🧪️tests"));
  const suites = tests.filter((source) => REGISTERS.test(source.text));
  const others = tests.filter((source) => !suites.includes(source)).map((source) => ({ ...source, exported: [...source.text.matchAll(EXPORTED)].map(([, name]) => name!) }));
  const callers = [...tests, ...sources.filter((source) => source.path.endsWith("📜️script.ts"))];
  const forgotten = others.flatMap((source) => {
    if (!source.exported.length) return [source.path];
    return source.exported.filter((name) => !TEST_FUNCTION.test(name) && !callers.some((caller) => caller.path !== source.path && new RegExp(`\\b${name}\\b`, "u").test(caller.text))).map((name) => `${source.path}#${name}`);
  });
  if (forgotten.length) throw new Error(`Forms test modules or functions that no suite runs: ${forgotten.join(", ")}`);
  return { suites, others };
}

/** 🧪️ The registering suites below `artifact`, sorted and relative to it. */
export function discoverFormsSuites(artifact: string): string[] {
  return testModules(artifact).suites.map((source) => source.path);
}

/** 🧩️ The exported `test…` functions of the modules which register nothing themselves. */
export function discoverFormsFunctions(artifact: string): { path: string; names: string[] }[] {
  return testModules(artifact).others.map((source) => ({ path: source.path, names: source.exported.filter((name) => TEST_FUNCTION.test(name)) })).filter((row) => row.names.length);
}

/** 🌵️ The folders below `artifact` which own a test platform case, sorted and relative to it. */
export function discoverFormsCaseOwners(artifact: string): string[] {
  const owners = files(artifact).filter((path) => path.endsWith("/🥒️.feature") && path.split("/").at(-3) === "🧪️tests").map((path) => path.split("/").slice(0, -3).join("/"));
  return [...new Set(owners)].sort();
}

/** 🦀️ The package names of the artifact's Cargo workspace, in member order. */
export function discoverFormsCrates(artifact: string): string[] {
  const manifest = (path: string) => Bun.TOML.parse(readFileSync(join(artifact, path), "utf8")) as { package?: { name: string }; workspace?: { members: string[] } };
  const members = manifest("Cargo.toml").workspace!.members;
  const unlisted = files(artifact).filter((path) => path.endsWith("/Cargo.toml") && !members.includes(path.slice(0, -"/Cargo.toml".length)) && manifest(path).package);
  if (unlisted.length) throw new Error(`Forms Cargo packages outside the workspace: ${unlisted.join(", ")}`);
  return members.map((member) => manifest(`${member}/Cargo.toml`).package!.name);
}
