import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
const path = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧰️writer/🪟️straight-opening-axis/🦀️.rs";
const stage = resolve(import.meta.dir, '🗑️generated/ifc-straight-opening-placement-source-indexed/tree');
const p = Bun.spawnSync(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt','--edition','2021','--emit','stdout'], { cwd: process.cwd(), stdin: new Blob([readFileSync(resolve(stage,path))]), stdout: 'ignore', stderr: 'pipe' });
if (p.exitCode !== 0) throw new Error(new TextDecoder().decode(p.stderr));
console.log(JSON.stringify({path,parsed:true}));
