const { existsSync } = require("node:fs");
const { spawnSync } = require("node:child_process");
const { join } = require("node:path");
const [name, site, ...options] = process.argv.slice(2);
const plan = options[0] === "--plan";
const memory = options[plan ? 1 : 0];
if (!/^[a-z][a-z0-9-]{0,40}$/u.test(name ?? "") || !/^[a-z][a-z0-9-]{0,14}$/u.test(site ?? "") ||
    options.length !== (plan ? 2 : 1) || !["1792", "2304", "2560", "4096", "5632", "6144"].includes(memory))
  throw Error("Usage: build-poc-release-lean.cjs <capture> <site> [--plan] <1792|2304|2560|4096|5632|6144>");
const area = join(__dirname, "🗑️generated");
const capture = join(area, name + ".json");
if (existsSync(capture) || existsSync(join(area, site))) throw Error("The new release needs unused capture and site names");
const profile = { finalLto: "off", snapshotCgu: 32, finalCgu: 32, linkMap: false };
const compile = ["repo", "capacity", "run", "--memory=" + memory, "--", process.execPath, join(__dirname, "build-current-slim.cjs"), name];
const assemble = [process.execPath, join(__dirname, "assemble-current-release.cjs"), name, String(process.pid), site];
if (plan) { console.log(JSON.stringify({profile, compile, assemble})); process.exit(0); }
const env = { ...process.env, PDF_COMPONENT_JOBS: "1", PDF_COMPONENT_FINAL_LTO: "off",
  PDF_SNAPSHOT_CODEGEN_UNITS: "32", PDF_COMPONENT_CODEGEN_UNITS: "32", PDF_COMPONENT_LINK_MAP: "0" };
for (const step of [compile, assemble]) {
  if (step === assemble && !existsSync(capture)) throw Error("Cargo finished without a capture");
  if (step === assemble) {
    const { readFileSync } = require("node:fs"), { createHash } = require("node:crypto");
    const document = JSON.parse(readFileSync(capture, "utf8"));
    if (document.schema !== "semio.cargo.capture/v1" || document.exit?.status !== 0 || !document.receipt?.path) throw Error("Missing successful Cargo capture");
    const bytes = readFileSync(document.receipt.path);
    if (createHash("sha256").update(bytes).digest("hex") !== document.receipt.sha256) throw Error("Cargo receipt digest mismatch");
    require("./carrier-profile-check.cjs").verifyCarrier(document, JSON.parse(bytes));
  }
  const result = spawnSync(step[0], step.slice(1), { stdio: "inherit", env });
  if (result.status !== 0) throw Error("Release step failed: " + step[0] + " (" + (result.signal ?? result.status ?? result.error) + ")");
}
