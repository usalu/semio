/** 🕸️ Lists per TypeScript artifact package what the compiler reads for its source and its registered suites, the way `check` calls it (no tsconfig), grouped by where the files lie. */
import {spawnSync} from "node:child_process";
import {existsSync, readFileSync} from "node:fs";
import {dirname, join, relative, resolve} from "node:path";
import ts from "typescript";

const workspace = process.cwd();
const options = ts.parseCommandLine(["--noEmit", "--allowImportingTsExtensions", "--module", "ESNext", "--moduleResolution", "Bundler", "--resolveJsonModule", "--allowSyntheticDefaultImports", "--strict", "--skipLibCheck", "--target", "ES2022"]).options;
const host = ts.createCompilerHost(options), read = host.getSourceFile.bind(host), parsed = new Map<string, ts.SourceFile | undefined>();
host.getSourceFile = (name, language, ...rest) => parsed.has(name) ? parsed.get(name) : parsed.set(name, read(name, language, ...rest)).get(name);
const projects = spawnSync("git", ["ls-files", "-z", "--", "*📋️project.json"], {encoding: "utf8", maxBuffer: 1 << 26}).stdout.split("\0").filter((name) => name && !name.startsWith(".🧬semio") && existsSync(name));
const rows: unknown[] = [];
for (const name of projects) {
  const document = JSON.parse(readFileSync(name, "utf8")), declared = document.metadata?.semio?.artifactPackage?.source;
  if (!declared) continue;
  const root = dirname(name), source = resolve(root, declared), artifact = resolve(root, "../..");
  const script = existsSync(join(root, "📜️script.ts")) ? readFileSync(join(root, "📜️script.ts"), "utf8") : "";
  const suites = [...(script.match(/suites\s*:\s*\[([^\]]*)\]/u)?.[1] ?? "").matchAll(/["']([^"']+)["']/gu)].map((found) => resolve(artifact, found[1]!));
  const program = ts.createProgram([source, ...suites.filter(existsSync)], options, host);
  const files = program.getSourceFiles().map((file) => relative(workspace, file.fileName)).filter((file) => !file.startsWith("..") && !file.includes("node_modules"));
  const own = relative(workspace, artifact) + "/", outside = files.filter((file) => !file.startsWith(own));
  rows.push({project: document.name, suites: suites.length, files: files.length, outsideArtifact: outside.length, areas: [...new Set(outside.map((file) => file.split("/").slice(0, 3).join("/")))]});
  console.log(JSON.stringify(rows.at(-1)));
}
