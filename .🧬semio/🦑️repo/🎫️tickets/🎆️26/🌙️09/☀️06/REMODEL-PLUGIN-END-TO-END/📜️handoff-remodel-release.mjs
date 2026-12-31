/** 🚚️ Runs the authored browser and installation gates after a successful managed release. */
import { lstat, mkdtemp, open, readFile, realpath } from "node:fs/promises";
import { basename, isAbsolute, join, relative, sep } from "node:path";

const owner = "os-dev:local-site-candidate:remodel:react";
const coreName = "semio_hub_remodel_component.core.wasm";
const sitePrefix = "Local site remodel: ";
const outputPrefix = "VERIFICATION_OUTPUT ";
const sha256 = /^[a-f0-9]{64}$/u;

/** 🧾️ Reads the matching local site and unique independent Remodel core from one producer transcript. */
export function releaseRecordV1(transcript) {
  const destinations = [];
  const receipts = [];
  for (const line of transcript.split(/\r?\n/u)) {
    if (line.startsWith(sitePrefix)) destinations.push(line.slice(sitePrefix.length));
    if (!line.startsWith("{")) continue;
    let row;
    try {
      row = JSON.parse(line);
    } catch {
      continue;
    }
    if (row?.owner === owner) receipts.push(row);
  }
  if (receipts.length !== 1 || destinations.length !== 1) throw Error("One native Remodel release receipt required");
  const { version, variant, path: candidate, receiptSha256: receipt, nativeCores } = receipts[0];
  if (version !== 1 || variant !== "remodel" || candidate !== destinations[0] || !isAbsolute(candidate) || !validDigest(receipt)) {
    throw Error("Invalid native Remodel release receipt");
  }
  if (!Array.isArray(nativeCores)) throw Error("Authenticated native browser cores required");
  const matching = nativeCores.filter(core => core?.pluginId === "remodel" && core.file === coreName);
  if (matching.length !== 1) throw Error("One authenticated native Remodel core required");
  const [core] = matching;
  if (typeof core.path !== "string" || !isAbsolute(core.path) || basename(core.path) !== coreName ||
      !validDigest(core.sha256) || !Number.isSafeInteger(core.bytes) || core.bytes <= 0) {
    throw Error("Invalid independent Remodel core observation");
  }
  return { candidate, receipt, core };
}

function validDigest(value) {
  return typeof value === "string" && sha256.test(value);
}

function isInside(directory, child) {
  const path = relative(directory, child);
  return Boolean(path && !isAbsolute(path) && path !== ".." && !path.startsWith(".." + sep));
}

async function managedBun(args, env, output) {
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", ...args], {
    env,
    stdio: ["ignore", output ?? "inherit", output ?? "inherit"],
  });
  const result = await child.exited;
  if (result !== 0) throw Error(basename(args[0]) + " exited with status " + result);
}

async function handoff(sourceLog, pages, ...extra) {
  if (!sourceLog || !pages || extra.length) throw Error("Provide <successful-release-log> <Pages-checkout>");
  const generated = await realpath(join(import.meta.dir, "🗑️generated"));
  const [log, destination] = await Promise.all([realpath(sourceLog), realpath(pages)]);
  if (!isInside(generated, log) || !(await lstat(log)).isFile()) throw Error("An owned producer transcript is required");
  const { candidate, receipt, core } = releaseRecordV1(await readFile(log, "utf8"));
  const observed = await lstat(core.path);
  if (!observed.isFile() || observed.size !== core.bytes) throw Error("The authenticated Remodel core extent changed");
  const environment = { ...process.env, SEMIO_REMODEL_EXPECTED_CORE_SHA256: core.sha256 };
  const working = await mkdtemp(join(generated, "handoff-"));
  const browserLog = join(working, "verify.log");
  console.log("Verifying authored candidate " + candidate + "\nBrowser log " + browserLog);
  const output = await open(browserLog, "wx");
  try {
    await managedBun([join(import.meta.dir, "📜️verify-remodel-local-site.mjs"), candidate, receipt, core.path], environment, output.fd);
  } finally {
    await output.close();
  }
  const lines = (await readFile(browserLog, "utf8")).split(/\r?\n/u).filter(line => line.startsWith(outputPrefix));
  if (lines.length !== 1) throw Error("One authored browser verification output required");
  const witness = await realpath(lines[0].slice(outputPrefix.length));
  if (!isInside(generated, witness) || !(await lstat(join(witness, "browser-journeys-passed.json"))).isFile()) {
    throw Error("Complete authored browser verification required");
  }
  const install = [join(import.meta.dir, "📜️install-remodel-local-site.ts"), candidate, receipt, witness, destination];
  await managedBun([...install, "--dry-run"], environment);
  await managedBun(install, environment);
}

if (import.meta.main) await handoff(...process.argv.slice(2));
