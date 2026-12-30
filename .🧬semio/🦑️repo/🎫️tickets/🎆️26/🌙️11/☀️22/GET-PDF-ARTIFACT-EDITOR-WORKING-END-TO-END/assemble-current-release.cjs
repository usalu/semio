const { readFileSync } = require("node:fs");
const { createHash } = require("node:crypto");
const { verifyDefaultFinalProfile, verifyFinalOnlyLtoCapture } = require("./final-only-component-profile.cjs");
const { spawnSync } = require("node:child_process");
const { basename, join } = require("node:path");
const { setTimeout: delay } = require("node:timers/promises");

const [, , name, compiler, siteName = "out"] = process.argv;
if (!/^[a-z][a-z0-9-]{0,40}$/u.test(name ?? "") || !/^[1-9][0-9]*$/u.test(compiler ?? "") || !/^[a-z][a-z0-9-]{0,14}$/u.test(siteName)) {
  throw new Error("Usage: assemble-current-release.cjs <capture basename> <repo cargo process ID> [site basename]");
}
const area = join(__dirname, "🗑️generated");
const capture = join(area, name + ".json");
const packageName = "semio-hub-stdio-pdf-1-7-editor-prototype-component";
const stage = ["bun", "--", join(__dirname, "stage-component.ts"), "stage", packageName, capture, "--exact"];
const site = ["bun", "--", join(__dirname, "build-pdf-site.ts")];
const finalLto = process.env.PDF_COMPONENT_FINAL_LTO;
if (finalLto !== undefined && finalLto !== "off") throw new Error("Unsupported final-only PDF LTO option");

function exactReceipt() {
  let payload;
  try { payload = JSON.parse(readFileSync(capture, "utf8")); }
  catch (error) {
    if (error.code === "ENOENT") return false;
    throw error;
  }
  if (payload.schema !== "semio.cargo.capture/v1" || payload.exit.status !== 0 || !payload.receipt?.path) {
    throw new Error("Cargo capture failed or has no provenance: " + basename(capture));
  }
  const targetUnits = owner => payload.graph?.units?.filter(unit => unit.packageName === owner &&
    unit.platform === "wasm32-wasip2" && unit.kind === "library" && unit.operation === "build");
  if (finalLto === "off") {
    const received = readFileSync(payload.receipt.path);
    if (createHash("sha256").update(received).digest("hex") !== payload.receipt.sha256) throw new Error("Cargo provenance receipt digest changed");
    verifyFinalOnlyLtoCapture(payload.command, JSON.parse(received).args, targetUnits(packageName));
  } else {
    verifyDefaultFinalProfile(payload.command);
  }
  const snapshotOpt = process.env.PDF_SNAPSHOT_OPT_LEVEL;
  if (snapshotOpt !== undefined) {
    const received = readFileSync(payload.receipt.path);
    if (createHash("sha256").update(received).digest("hex") !== payload.receipt.sha256) throw new Error("Cargo provenance receipt digest changed");
    require("./snapshot-opt-profile.cjs").verifySnapshotOpt(payload, JSON.parse(received), snapshotOpt);
  }
  for (const [expected, owner] of [
    [process.env.PDF_SNAPSHOT_CODEGEN_UNITS, "semio-s-artifact-stdio-pdf-snapshot-2"],
    [process.env.PDF_COMPONENT_CODEGEN_UNITS, packageName],
  ]) {
    if (expected === undefined) continue;
    const units = targetUnits(owner);
    const profile = units?.length === 1 ? units[0].compilerProfile : null;
    if (expected !== "32" || profile?.name !== "dev" || profile.codegen_units !== 32 || profile.opt_level !== (owner === "semio-s-artifact-stdio-pdf-snapshot-2" && snapshotOpt === "1" ? "1" : "s") ||
        profile.lto !== "thin" || !profile.debug_assertions || !profile.overflow_checks) {
      throw new Error("Cargo capture has a different effective profile for " + owner);
    }
  }
  return true;
}

function repo(args) {
  const result = spawnSync("repo", args, { stdio: "inherit", env: { ...process.env, PDF_SITE_NAME: siteName } });
  if (result.status !== 0) throw new Error("Release step failed: " + args[0] + " (" + (result.signal ?? result.status ?? result.error) + ")");
}

async function assemble() {
  while (!exactReceipt()) {
    try { process.kill(Number(compiler), 0); }
    catch (error) {
      if (error.code !== "ESRCH" || !exactReceipt()) throw new Error("The compiler finished without a successful capture", { cause: error });
    }
    await delay(2000);
  }
  repo(["tools", "exec", "--light", ...stage, "--plan"]);
  repo(["capacity", "run", "--memory=2048", "--", "repo", "tools", "exec", "--light", ...stage]);
  repo(["capacity", "run", "--memory=3328", "--", "repo", "tools", "exec", "--light", ...site, "build", "prototype"]);
  repo(["capacity", "run", "--memory=512", "--", "repo", "tools", "exec", "--light", ...site, "audit", "prototype"]);
  repo(["tools", "exec", "--light", "bun", "--", join(__dirname, "seal-pages-release.ts"), capture, join(area, siteName)]);
}

assemble().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
