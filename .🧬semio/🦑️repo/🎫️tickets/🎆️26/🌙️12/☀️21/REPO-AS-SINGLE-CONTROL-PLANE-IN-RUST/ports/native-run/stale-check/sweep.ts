/** 🧹️ Infers the input groups of every TypeScript artifact package in one process and reports the packages whose inference fails, so a closure that cannot resolve shows before a graph build does. Argument: first index. */
import {readFileSync, existsSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {dirname, join} from "node:path";

const workspace = process.cwd(), library = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const inference = await import(join(library, "🕸️graph/📥️inference/🟨️.mjs"));
await inference.libraryBootstrap;
const assembly = await import(join(library, "🕸️graph/📥️inference/🧱️project-assembly/🟨️.mjs"));
const projects = spawnSync("git", ["ls-files", "-z", "--", "*📦️packages/🟦️typescript/📋️project.json"], {encoding: "utf8", maxBuffer: 1 << 26}).stdout.split("\0").filter((name) => name && !name.startsWith(".🧬semio") && existsSync(name) && existsSync(join(dirname(name), "📜️script.ts")) && readFileSync(join(dirname(name), "📜️script.ts"), "utf8").includes("runArtifactTypeScriptPackageMain")).sort();
for (let index = Number(process.argv[2] ?? 0); index < projects.length; index++) {
  const root = dirname(projects[index]!);
  try {
    const groups = await assembly.projectInputs(JSON.parse(readFileSync(projects[index]!, "utf8")), root, workspace, new Map(), undefined, "source");
    console.log("ok", index, projects.length, (groups.artifactSources ?? []).length, root);
  } catch (error) {
    console.log("failed", index, projects.length, root, String((error as Error).message).slice(0, 300));
  }
  if (process.memoryUsage().rss > 1.5e9) process.exit(0);
}
