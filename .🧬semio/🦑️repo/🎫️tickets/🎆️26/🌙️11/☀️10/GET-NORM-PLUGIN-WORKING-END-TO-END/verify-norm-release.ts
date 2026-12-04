import { closeSync, mkdirSync, openSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { publishedModules, root, startSweepCommand } from "./guarded-play.ts";
import { holdNormSourceSnapshot, inspectNormSourceCohort } from "./verify-norm-source-cohort.ts";

const output = join(import.meta.dirname, "🗑️generated");
const components = ["norm-energy", "norm-eurocode-materials", "norm-eurocode", "norm", "norm-eurocode-structural"];
const standards = ["din4108", "din16798", "din18599", "en1990", "en1991", "en1992", "en1993", "en1994", "en1995", "en1996", "en1997", "en1998", "en1999", "iso16757", "vdi3805"];
const modules = "🧰️framework/🛍️products/💻️os/🔨️modules";
const norm = "✏️s/🔌️plugins/📕️norm";
const en1992 = join(norm, "🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any");
const verifiedSources = [
  ...[
    "🏪️store/🧵️canonical-edit/🧵️borrowed/🦀️.rs",
    "🏪️store/🧵️canonical-edit/📖️reader/🦀️.rs",
    "🔌️plugin/🧵️instance/📥️staging/🔒️close-ladder/🦀️.rs",
    "🔌️plugin/🧵️instance/📄️docs/📥️staging/🧱️components/🦀️.rs",
  ].map(path => join(modules, path)),
  join(norm, "⚖️compliance/🧬️schema/🔣️.json"),
  join(norm, "📇️registry/🧬️contract/🖥️app-surface/✏️edit-rules/🎮️commands/🦀️.rs"),
  ...["⌨️command-args-and-dispatch", "🌳️report-tree", "🗂️design-case-surface/✏️case-edits"]
    .map(leaf => join(norm, "📇️registry/🧬️contract/🖥️app-surface", leaf, "🦀️.rs")),
  join(en1992, "✏️editor/🏷️field-meta/🦀️.rs"),
  join(en1992, "🧬️schema/📸️snapshot/🔣️.json"),
  join(en1992, "🧬️schema/💡️inferences/⚖️checks/⚓️anchor-evaluation/🩹️minimal-remedies/🦀️.rs"),
];
const inputBytes = verifiedSources.map(path => readFileSync(join(root, path)));
const retainedSnapshot = process.env.NORM_RELEASE_SNAPSHOT_ROOT;
const serial = process.env.NORM_RELEASE_SERIAL === "1";
const groupRemaining = process.env.NORM_RELEASE_GROUP_REMAINING === "1";
const minimumLaneFree = process.env.NORM_RELEASE_MINIMUM_LANE_FREE_BYTES;
if (serial && retainedSnapshot === undefined) throw Error("Single-guest publication requires a retained source snapshot");
if (groupRemaining && !serial) throw Error("Grouped recovery requires retained source verification");
const prefix = process.env.NORM_RELEASE_LOG_PREFIX ?? "codex-dec2";
if (!/^[a-z0-9-]{1,48}$/u.test(prefix)) throw Error("A finite release verification prefix is required");
const parallelism = process.env.NORM_RELEASE_PARALLELISM ?? "1";
if (parallelism !== "1" && parallelism !== "2") throw Error("The release verification accepts one or two compilation jobs");
const defaultMemory = parallelism === "2" ? 3072 : 2304;
const memory = Number(process.env.NORM_RELEASE_MEMORY_MIB ?? defaultMemory);
if (!Number.isSafeInteger(memory) || memory < defaultMemory || memory > 8192) {
  throw Error("Release memory must be a whole number between its default reservation and 8192 MiB");
}
const environment = { ...process.env, SEMIO_LANGUAGE: process.env.SEMIO_LANGUAGE ?? "en",
  SEMIO_COMPILER_PARALLELISM: parallelism, NATIVE_EXEC_TARGET: "workspace:components" };
const controller = new AbortController();
const { signal } = controller;
const stop = () => controller.abort();
const entry = ["repo", join(import.meta.dirname, "native-exec.ts"), root, "./📜️script.ts", "components"];

async function verifySnapshot(snapshot: string) {
  const proof = await holdNormSourceSnapshot(snapshot);
  for (const [index, path] of verifiedSources.entries()) {
    if (!readFileSync(join(snapshot, path)).equals(inputBytes[index]!)) {
      throw Error(`The release snapshot changed a checked source: ${path}`);
    }
  }
  return proof;
}

async function record(name: string, args: string[], env: NodeJS.ProcessEnv): Promise<number> {
  const descriptor = openSync(join(output, name + ".log"), "w");
  try {
    const status = await startSweepCommand(["repo", ...args], signal, {
      cwd: root, env, stdio: ["ignore", descriptor, descriptor], windowsHide: true,
    }).exit;
    writeFileSync(descriptor, `\n[verification] ${name} exit=${status}\n`);
    return status;
  } finally {
    closeSync(descriptor);
  }
}

mkdirSync(output, { recursive: true });
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
try {
  const retainedProof = retainedSnapshot === undefined ? undefined : await verifySnapshot(retainedSnapshot);
  const publication = process.env.SEMIO_OFFLOAD === "never"
    ? `${prefix}-norm-release-initialized-local` : `${prefix}-norm-release-initialized`;
  const snapshotArguments = retainedSnapshot === undefined ? [] : ["--snapshot-root", retainedSnapshot];
  const laneArguments = minimumLaneFree === undefined ? [] : ["--minimum-lane-free", minimumLaneFree];
  const active = serial ? await publishedModules(join(root, ".cache/b/p/m/browser/release")) : [];
  const complete = new Set(serial ? (await inspectNormSourceCohort(components, active, retainedSnapshot))
    .filter(row => row.verdict?.kind === "current").map(row => row.pluginId) : []);
  const remaining = components.filter(id => !complete.has(id));
  if (groupRemaining && remaining.some(id => id !== "norm" && id !== "norm-eurocode-structural")) {
    throw Error("Grouped recovery requires current Energy, Materials and Eurocode browser receipts");
  }
  const groups = !serial || groupRemaining
    ? (remaining.length === 0 ? [] : [remaining])
    : remaining.map(id => [id]);
  let status = 0;
  let snapshot = retainedSnapshot;
  for (const group of groups) {
    const name = serial ? `${publication}-${group.join("-and-")}` : publication;
    status = await record(name, ["capacity", "run", `--memory=${memory}`, `--cpu=${parallelism}`, "--",
      ...entry, "describe", ...group, "--profile", "release", "--facet", "browser", ...snapshotArguments, ...laneArguments],
      { ...environment, SEMIO_BUILD_MODE: "release" });
    if (status !== 0) break;
    const transcript = readFileSync(join(output, name + ".log"), "utf8");
    const match = [...transcript.matchAll(/^\[snapshot\] source root (.*) digest ([a-f0-9]{64})$/gm)].at(-1);
    if (!match?.[1]) throw Error("The release log has no retained source attestation");
    snapshot = match[1];
    const proof = await verifySnapshot(snapshot);
    if (proof.digest !== match[2] || (retainedProof !== undefined && proof.digest !== retainedProof.digest)) {
      throw Error("The release source digest does not match the retained checkout");
    }
    console.log(`[verification] ${group.join(", ")} published from ${proof.digest}`);
  }
  if (status !== 0) process.exitCode = status;
  else {
    if (snapshot === undefined) throw Error("Release verification requires an attested source snapshot");
    const [browser, comparison] = await Promise.allSettled([
      record(`${prefix}-release-play`, [join(import.meta.dirname, "verify-norm-replay-workflow.ts"),
        snapshot, "browser", ...standards], { ...environment, NORM_PLAY_REPLAY_PROFILE: "release",
        NORM_PLAY_REPLAY_LOG: `${prefix}-release-replay` }),
      record(`${prefix}-norm-profile-independence`,
        ["capacity", "run", "--memory=2048", "--cpu=1", "--",
          ...entry, "profile-independence", ...components, "--snapshot-root", snapshot], environment),
    ]);
    if (browser.status === "rejected") throw browser.reason;
    if (comparison.status === "rejected") throw comparison.reason;
    process.exitCode = browser.value || comparison.value;
  }
} catch (error) {
  if (!signal.aborted) throw error;
  process.exitCode = 130;
} finally {
  process.removeListener("SIGINT", stop);
  process.removeListener("SIGTERM", stop);
}
