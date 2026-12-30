const { existsSync } = require("node:fs");
const { spawnSync } = require("node:child_process");
const { join } = require("node:path");

const [name, site, ...options] = process.argv.slice(2);
const nativeAdmission = options.includes("--native-compiler-admission");
const memoryOptions = options.filter(option => /^--compiler-memory=[1-9][0-9]{2,5}$/u.test(option));
if (!/^[a-z][a-z0-9-]{0,40}$/u.test(name ?? "") || !/^[a-z][a-z0-9-]{0,14}$/u.test(site ?? "") || new Set(options).size !== options.length || memoryOptions.length > 1 || (nativeAdmission && memoryOptions.length) || options.some(option => !["--plan", "--native-compiler-admission", ...memoryOptions].includes(option))) {
  throw new Error("Usage: build-current-release.cjs <fresh capture name> <fresh site name> [--plan] [--native-compiler-admission|--compiler-memory=<MB>]");
}
const area = join(__dirname, "🗑️generated");
const capture = join(area, name + ".json");
const output = join(area, site);
const compiler = ["tools", "exec", "--light", "node", "--", join(__dirname, "build-current-slim.cjs"), name];
const memory = memoryOptions[0]?.split("=")[1] ?? "3840";
const compile = nativeAdmission ? compiler : ["capacity", "run", "--memory=" + memory, "--", "repo", ...compiler];
const assemble = ["tools", "exec", "--light", "node", "--", join(__dirname, "assemble-current-release.cjs"), name, String(process.pid), site];
if (existsSync(capture) || existsSync(output)) throw new Error("The new release needs an unused capture and site name");
if (options.includes("--plan")) {
  console.log(JSON.stringify({ capture, output, steps: [compile, assemble] }, null, 2));
  process.exit(0);
}
for (const args of [compile, assemble]) {
  const result = spawnSync("repo", args, { stdio: "inherit", env: { ...process.env, PDF_COMPONENT_JOBS: "1" } });
  if (result.status !== 0) throw new Error(`Release step ${args[0]} failed: ${result.error ?? result.signal ?? result.status}`);
}
