from pathlib import Path
import difflib

root=Path.cwd()
ticket=Path(__file__).parent
base=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library')
hooks=base/'🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs'
policy=base/'🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json'
messages=base/'🏃️process/🦀️cargo/🛤️native/🧬️schema/🔣️.json'
changes=[]
def edit(path, replacements):
    before=(root/path).read_text();after=before
    for old,new in replacements:
        if after.count(old)!=1: raise ValueError(f'preimage mismatch: {path} {old[:80]}')
        after=after.replace(old,new,1)
    changes.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))

edit(policy, [('        "approachImageFreeBytes": 4294967296,','        "approachImageFreeBytes": 4294967296,\n        "selectedVolumeAdmissionBytes": 8589934592,')])
edit(messages, [
 ('          "fullRetry": "[repo cargo] the disk is full; collected and running Cargo again ({attempt})",','          "selectedVolumeShort": "[repo cargo] the selected {kind} volume has {free} bytes free; at least {required} bytes are required before Cargo starts",\n          "selectedVolumeUnknown": "[repo cargo] the selected {kind} volume cannot be measured; Cargo did not start",\n          "fullRetry": "[repo cargo] the disk is full; collected and running Cargo again ({attempt})",'),
 ('          "fullRetry": "[repo cargo] die Platte ist voll; aufgeräumt und Cargo läuft erneut ({attempt})",','          "selectedVolumeShort": "[repo cargo] das ausgewählte {kind}-Volume hat {free} Byte frei; vor dem Cargo-Start sind mindestens {required} Byte erforderlich",\n          "selectedVolumeUnknown": "[repo cargo] das ausgewählte {kind}-Volume kann nicht gemessen werden; Cargo wurde nicht gestartet",\n          "fullRetry": "[repo cargo] die Platte ist voll; aufgeräumt und Cargo läuft erneut ({attempt})",')])
edit(hooks, [
 ('    let lane = held.as_ref().map(|held| held.id().to_owned());\n    let body', '    let lane = held.as_ref().map(|held| held.id().to_owned());\n    let placed = held.as_ref().map(|held| held.placed());\n    let selected_volume = || -> Result<(), i32> {\n        if !context.compile { return Ok(()); }\n        let Some(placed) = placed.as_ref() else { return Ok(()); };\n        if (context.stop)() { return Err(130); }\n        let required = unit_policy::policy()["selectedVolumeAdmissionBytes"].as_u64().expect("selected volume admission bytes");\n        for (kind, path) in [("target", &placed.target), ("build", &placed.build), ("temporary", &placed.temporaries)] {\n            let Some((_, free)) = lanes::volume_bytes(path) else { eprintln!("{}", message("selectedVolumeUnknown", &[("kind", kind.to_owned())])); return Err(75); };\n            if free < required { eprintln!("{}", message("selectedVolumeShort", &[("kind", kind.to_owned()), ("free", free.to_string()), ("required", required.to_string())])); return Err(75); }\n        }\n        if (context.stop)() { return Err(130); }\n        Ok(())\n    };\n    let body'),
 ('        if context.compile { if let Err(code) = ensure_lock(context, store) { return Ok(Run { code, full: false }); } }','        if let Err(code) = selected_volume() { return Ok(Run { code, full: false }); }\n        if context.compile { if let Err(code) = ensure_lock(context, store) { return Ok(Run { code, full: false }); } }'),
 ('        let run = || {\n            let watch = Arc::new(Mutex::new(Watch::default()));','        let run = || {\n            if let Err(code) = selected_volume() { return Run { code, full: false }; }\n            let watch = Arc::new(Mutex::new(Watch::default()));'),
 ('    let placed = held.placed();\n    std::env::set_var("CARGO_TARGET_DIR", &placed.target);','    let placed = placed.as_ref().expect("held lane placement");\n    std::env::set_var("CARGO_TARGET_DIR", &placed.target);')])
(ticket/'selected-volume-admission.patch').write_text(''.join(changes))
print('Staged exact-preimage patch only; no source files written.')
