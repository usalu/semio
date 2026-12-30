import {readFile} from "node:fs/promises";
import {dirname, resolve} from "node:path";
import {releaseCutFindings} from "./release-cut-contract.ts";

const root = resolve(process.argv[2] ?? ".");
const energy = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot";
const xlsx = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema";
const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const backbone = `${os}/🏪️store/🔗️backbone`;
const derived = `${os}/🏪️store/⚙️engine/🔭️derived-replay`;
const plugin = `${os}/🔌️plugin`;
const findings = await releaseCutFindings(root, process.argv.includes("--current-energy"));

for (const [file, markers] of [
  [`${energy}/🦀️.rs`, ["native.scoped_stage(|native|->Result<_,ValueError>"]],
  [`${energy}/🛬️native/🦀️.rs`, ["as FromValue>::from_value_controlled(&record.portable_weather", "ToValue::to_value_controlled(&snapshot.portable_weather"]],
  [`${xlsx}/🗣️vocabulary/🦀️.rs`, ["pub fn worksheet_cells_protected("]],
] as const) {
  const contents = await readFile(resolve(root, file), "utf8");
  for (const marker of markers) if (!contents.includes(marker)) findings.push(`${file}: ${marker}`);
}

const xlsxDispatcher = await readFile(resolve(root, xlsx, "🧬️mutations/🦀️.rs"), "utf8");
if (xlsxDispatcher.includes('"🧊️set-worksheet-pane/🦀️.rs"')) {
  const descriptor = `${xlsx}/🧬️mutations/🧊️set-worksheet-pane/🔣️.json`;
  if (!await Bun.file(resolve(root, descriptor)).exists()) findings.push(`${descriptor}: missing MutationLeaf authority`);
}

for (const [owner, name] of [
  [backbone, "replay-ordinary.rs"],
  [backbone, "member-inbound.rs"],
  [`${plugin}/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange`, "🧾️replay/🦀️.rs"],
  [`${plugin}/🧵️instance/📄️docs/🦠️envelope`, "📥️staging/replay-ingress.rs"],
  [`${plugin}/🧵️instance/🔌️plugin-app-impl`, "🧾️replay/🦀️.rs"],
]) {
  const contents = await readFile(resolve(root, owner, "🦀️.rs"), "utf8");
  const module = `${owner}/${name}`;
  if (contents.includes(`#[path = "${name}"]`) && !await Bun.file(resolve(root, module)).exists()) findings.push(`${module}: missing mounted source`);
}

const replayProbe = `${derived}/🔏️replay-probe/🦀️.rs`;
const probe = await readFile(resolve(root, replayProbe), "utf8");
const derivedRoot = await readFile(resolve(root, derived, "🦀️.rs"), "utf8");
if (probe.includes("semio_os_spr::ids::EDIT_MAXIMUM_BYTES")) findings.push(`${replayProbe}: stale edit bound path`);
if (probe.includes("use semio_framework_replication_ids::EDIT_MAXIMUM_BYTES;")) {
  const manifest = resolve(root, derived, "📦️packages/🦀️rust/Cargo.toml");
  const dependencies = Bun.TOML.parse(await readFile(manifest, "utf8")).dependencies as Record<string, {path?: string}> | undefined;
  const owner = dependencies?.["semio-framework-replication-ids"]?.path;
  if (!owner || !await Bun.file(resolve(dirname(manifest), owner, "Cargo.toml")).exists()) findings.push(`${derived}: missing replication edit bound dependency`);
}
if (derivedRoot.includes("TransitionReplayCandidate")) {
  const folder = dirname(resolve(root, replayProbe));
  const mounted = [...probe.matchAll(/#\[path\s*=\s*"([^"]+)"\s*\]\s*mod\s+\w+\s*;/gu)].map(match => match[1]!);
  const code = [derivedRoot, probe, ...await Promise.all(mounted.map(name => readFile(resolve(folder, name), "utf8")))].join("\n");
  for (const type of ["TransitionCandidateResult", "TransitionReplayCandidate"]) {
    const definitions = [...code.matchAll(new RegExp(`\\b(?:enum|struct|type)\\s+${type}\\b`, "gu"))];
    if (definitions.length !== 1) findings.push(`${derived}: expected one mounted ${type} definition, found ${definitions.length}`);
  }
  for (const step of ["begin", "advance", "close"]) {
    const definitions = [...code.matchAll(new RegExp(`\\bfn\\s+${step}_transition_replay_candidate\\b`, "gu"))];
    if (definitions.length !== 1) findings.push(`${derived}: expected one ${step} transition candidate entry point, found ${definitions.length}`);
  }
  const ordinary = await readFile(resolve(root, backbone, "replay-ordinary.rs"), "utf8");
  if (!ordinary.includes("ReplayOrdinaryStep::Ready") || !ordinary.includes("pub fn ready<")) findings.push(`${backbone}: missing funded ordinary replay readiness`);
}

if (findings.length) {
  console.error(findings.join("\n"));
  process.exitCode = 1;
} else console.log(`Release compiler landmarks verified in ${root}`);
