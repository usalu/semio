/** 🏠️ Copies selected production files into the existing private release source. */
import { copyFile, mkdir, realpath } from "node:fs/promises";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = await realpath(resolve(ticket, "../../../../../../.."));
const release = await realpath(join(homedir(), ".rb/rc-bdc1"));
if (release === root || !relative(root, release).startsWith("..")) throw Error("A separate release source is required");

const standard = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any";
const assembly = [
  "📚️examples/🧱️components/🦀️.rs",
  "📚️examples/🧱️components/🏠️two-dwellings.json",
  "📚️examples/🧱️components/🧬️assembly.schema.json",
  "📚️examples/📦️packages/🦀️rust/Cargo.toml",
  "✏️editor/📚️examples/🦀️.rs",
  "✏️editor/🎮️commands/🎬️set-active-example/🦀️.rs",
  "✏️editor/🎭️modes/📷️capture/🪟️windows/🖼️frames/🦀️.rs",
];
const constraints = [
  "✏️editor/⚙️engine/🏭️reconstruction/🦀️.rs",
  "✏️editor/⚙️engine/🏭️reconstruction/🏗️engine-core/🦀️.rs",
  "✏️editor/⚙️engine/🏭️reconstruction/🧷️capture-priors/🦀️.rs",
  "✏️editor/⚙️engine/🏭️reconstruction/🧊️dense-and-meshing-stages/🦀️.rs",
  "✏️editor/🧵️reconstruction-session/🏃️run-job/🦀️.rs",
  "✏️editor/🧵️reconstruction-session/🔑️trace-checkpoint-and-ingestion/🦀️.rs",
  "✏️editor/🧵️reconstruction-session/🧭️run-contract/🦀️.rs",
  "✏️editor/🧵️reconstruction-session/📣️run-ending/🦀️.rs",
  "✏️editor/🧵️reconstruction-session/🔣️.json",
  "✏️editor/🎮️commands/🎞️import-frames/🦀️.rs",
  "✏️editor/🎮️commands/🎥️import-video/🦀️.rs",
  "✏️editor/🧰️kit/🧭️guidance/🦀️.rs",
];
const stage = process.argv[2] ?? "assembly";
const paths = { assembly, constraints }[stage];
if (!paths) throw Error(`Unknown release stage ${stage}`);
for (const path of paths) {
  const source = join(root, standard, path);
  const target = join(release, standard, path);
  await mkdir(dirname(target), { recursive: true });
  await copyFile(source, target);
}
console.log(`Staged ${paths.length} files in ${release}`);
