#!/usr/bin/env python3
"""🧩️ Prepared edits that mount the native shell's rerun of overtaken actions (`🖥️wgpu-scopes.md`). `check` verifies every
anchor and writes nothing, `apply` writes all files or nothing.

Run: python3 -I -B apply-native-rerun.py check|apply"""
import os, sys

ROOT = os.path.abspath(__file__).split("/.🧬semio/")[0]
ENGINE = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
BRIDGE = ENGINE + "🌉️ProgramBridge/🎯️targets/🧊️wgpu/"
SHELL = ENGINE + "🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/"
ROOT_FILE = BRIDGE + "🦀️.rs"
ENTRY = BRIDGE + "🌉️program-bridge-entry/🦀️.rs"
EXCHANGE = BRIDGE + "🧳️wasm-program-exchange/🦀️.rs"
DISPATCH = SHELL + "🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs"
COMMAND = SHELL + "🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs"
PUMPS = SHELL + "🚰️frame-pumps/🧭️pumps/🦀️.rs"

EDITS = [
    ("N1", EXCHANGE,
     '#[cfg(not(target_arch = "wasm32"))]\n#[path = "💾️save/🦀️.rs"]\npub mod native_save;',
     '#[cfg(not(target_arch = "wasm32"))]\n#[path = "🧾️settlements/🦀️.rs"]\npub mod native_settlements;\n\n#[cfg(not(target_arch = "wasm32"))]\n#[path = "💾️save/🦀️.rs"]\npub mod native_save;'),
    ("N2", EXCHANGE,
     "        observe_ephemeral(instance_id, &outcome.frames).await;\n        Ok(outcome)",
     "        observe_ephemeral(instance_id, &outcome.frames).await;\n        super::native_settlements::observe(instance_id, &outcome);\n        Ok(outcome)"),
    ("N3", ROOT_FILE,
     "use semio_renderer_wgpu_program_exchange::{native_handle_doors, native_save, wasm_program_exchange};",
     "use semio_renderer_wgpu_program_exchange::{native_handle_doors, native_save, native_settlements, wasm_program_exchange};"),
    ("N4", ROOT_FILE,
     '#[path = "🌉️program-bridge-entry/🦀️.rs"]\nmod program_bridge_entry;',
     '#[path = "🌉️program-bridge-entry/🦀️.rs"]\nmod program_bridge_entry;\n#[path = "🔁️landed/🦀️.rs"]\nmod landed;'),
    ("N5", ENTRY,
     "    pub fn destroy_app(&self, instance_id: u32) {\n",
     "    pub fn destroy_app(&self, instance_id: u32) {\n        self.forget_held(instance_id);\n"),
    ("N6", ENTRY,
     "    pub async fn load_app_document_archive(&self, instance_id: u32, archive: &protocol::DocumentArchivePack) -> Result<(), ProgramFault> {\n",
     "    pub async fn load_app_document_archive(&self, instance_id: u32, archive: &protocol::DocumentArchivePack) -> Result<(), ProgramFault> {\n        self.close_held(instance_id);\n"),
    ("N7", ENTRY,
     'if origin.receiver!=id||cancelled.load(Ordering::Acquire){return Err("document.load-cancelled".into())}\n',
     'if origin.receiver!=id||cancelled.load(Ordering::Acquire){return Err("document.load-cancelled".into())}\n        self.close_held(id);\n'),
    ("N8", DISPATCH,
     "program.handle_action(session.instance_id, &action_json, &live_view_state).await;",
     "program.handle_action_landed(session.instance_id, &action_json, &live_view_state).await;"),
    ("N9", COMMAND,
     "program.handle_command(session.instance_id, &command_json, &live_view_state).await;",
     "program.handle_command_landed(session.instance_id, &command_json, &live_view_state).await;"),
    ("N10", COMMAND,
     "    async fn apply_settled_session_command(",
     "    pub async fn apply_settled_session_command("),
    ("N11", PUMPS,
     "        let mut publications = Vec::new();\n",
     """        let mut settled = false;
        for session in [self.docs.session.clone(), self.docs.spawned_session.clone()].into_iter().flatten() {
            let Some(program) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned() else { continue };
            for answer in program.settle_held(session.instance_id).await {
                settled = true;
                let applied = match answer {
                    Ok(result) => self.as_actions().apply_settled_session_command("rerun", session.clone(), result).await,
                    Err(refusal) => Err(self.prefs.refused_guest_call(refusal, &session.app, &mut self.chrome)),
                };
                if let Err(error) = applied {
                    self.prefs.note_dispatch_fault(&error, &mut self.chrome);
                }
            }
        }
        let mut publications = Vec::new();
"""),
    ("N12", PUMPS,
     "        if publications.is_empty() {\n            return false;\n        }",
     "        if publications.is_empty() {\n            return settled;\n        }"),
    ("N13", PUMPS,
     "        let mut told = false;\n        for (spawned, controller_id, owner, mut publication) in publications {",
     "        let mut told = settled;\n        for (spawned, controller_id, owner, mut publication) in publications {"),
]


def main(argv):
    mode = argv[0] if argv else "check"
    if mode not in ("check", "apply"):
        sys.exit("usage: apply-native-rerun.py check|apply")
    files, changed, placed, missing = {}, set(), [], []
    for name, path, old, new in EDITS:
        if path not in files:
            with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
                files[path] = handle.read()
        if "\r\n" in files[path]:
            old, new = old.replace("\n", "\r\n"), new.replace("\n", "\r\n")
        if new in files[path]:
            placed.append(name)
        elif files[path].count(old) != 1:
            missing.append(f"{name}: {path}: {files[path].count(old)} matches of {old[:90]!r}")
        else:
            files[path] = files[path].replace(old, new)
            changed.add(path)
    if missing:
        print("\n".join(missing))
        sys.exit(1)
    if mode == "apply":
        for path in sorted(changed):
            with open(os.path.join(ROOT, path), "w", encoding="utf-8", newline="") as handle:
                handle.write(files[path])
    print(f"{mode}: {len(EDITS)} edits fit, {len(placed)} already in place, {len(changed)} files {'written' if mode == 'apply' else 'would change'}")


main(sys.argv[1:])
