import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const unit=root+"🧪️tests/🔬️unit/🦀️.rs", integration=root+"🧪️tests/🔬️unit/🧩️production-and-clipboard/🦀️.rs";
const a=await readFile(unit,"utf8"),b=await readFile(integration,"utf8");
const old='#[path = "📋️manifest-and-io/🦀️.rs"]\nmod manifest_and_io;\n';
assert.equal(a.split(old).length,2);
const imports='use semio_s_artifact_process_process3d_editor::{create_process3d_app, process3d_io, PROCESS_3D_PLAY_BODY_ARTIFACT, PROCESS_3D_PLAY_BODY_CATALOGUE, PROCESS_3D_PLAY_BODY_WORKSHOP, PROCESS_3D_PLAY_BODY_INSPECTION};\nuse semio_s_artifact_process_process3d_modes as edit;\nuse semio_s_artifact_process_process3d_modes::windows::workpiece;\nuse semio_plugin::{ArtifactView, ConfigView, HistoryView, MediaClass, MediaError, MediaForm, MediaPayload, MediaType};\n\n#[path = "../📋️manifest-and-io/🦀️.rs"]\nmod manifest_and_io;\n';
const anchor='#[path = "../🏭️production-envelope/🦀️.rs"]';assert.equal(b.split(anchor).length,2);
export const plannedEdits=[[unit,a,a.replace(old,"")],[integration,b,b.replace(anchor,imports+"\n"+anchor)]];
for(const [path,,after] of plannedEdits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString())}
console.log("Manifest/media tests staged in existing integration target; no production writes.");
