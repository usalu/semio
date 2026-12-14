import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
const root = process.cwd();
const stage = resolve(import.meta.dir, '🗑️generated/ifc-original-window-fill-proof/tree');
const paths = ["✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🪟️opening-frames/🦀️.rs","✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🪟️opening-frames/🚪️ifc-door/🦀️.rs","✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🪟️opening-frames/🚪️ifc-door/🚪️fill/🦀️.rs","✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🪟️opening-frames/🪟️ifc-straight/🦀️.rs","✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🪟️opening-frames/🪟️ifc-straight/🪟️fill/🦀️.rs"];
for (const path of paths) {
  const child = Bun.spawnSync(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt','--edition','2021','--emit','stdout'], { cwd: root, stdin: new Blob([readFileSync(resolve(stage,path))]), stdout: 'ignore', stderr: 'pipe' });
  if (child.exitCode !== 0) throw new Error(path + ': ' + new TextDecoder().decode(child.stderr));
  console.log(JSON.stringify({path, parsed:true}));
}
