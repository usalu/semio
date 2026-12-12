from pathlib import Path
import difflib
root=Path.cwd();ticket=Path(__file__).parent
base=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library')
hooks=base/'🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs'
messages=base/'🏃️process/🦀️cargo/🛤️native/🧬️schema/🔣️.json'
changes=[]
def edit(path, replacements):
 before=(root/path).read_text();after=before
 for old,new in replacements:
  if after.count(old)!=1: raise ValueError(f'preimage mismatch: {path} {old[:80]}')
  after=after.replace(old,new,1)
 changes.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
edit(messages,[
 ('          "fullRetry": "[repo cargo] the disk is full; collected and running Cargo again ({attempt})",','          "retryVolumeShort": "[repo cargo] not retrying: selected {kind} volume has {free} bytes free, below the {required} byte recovery floor; preserving the Cargo failure",\n          "retryVolumeUnknown": "[repo cargo] not retrying: selected {kind} volume cannot be measured; preserving the Cargo failure",\n          "fullRetry": "[repo cargo] the disk is full; collected and running Cargo again ({attempt})",'),
 ('          "fullRetry": "[repo cargo] die Platte ist voll; aufgeräumt und Cargo läuft erneut ({attempt})",','          "retryVolumeShort": "[repo cargo] kein erneuter Versuch: das ausgewählte {kind}-Volume hat {free} Byte frei, unter der Wiederherstellungsgrenze von {required} Byte; der Cargo-Fehler bleibt erhalten",\n          "retryVolumeUnknown": "[repo cargo] kein erneuter Versuch: das ausgewählte {kind}-Volume kann nicht gemessen werden; der Cargo-Fehler bleibt erhalten",\n          "fullRetry": "[repo cargo] die Platte ist voll; aufgeräumt und Cargo läuft erneut ({attempt})",')])
edit(hooks,[
 ('    let lane = held.as_ref().map(|held| held.id().to_owned());\n    let body','    let lane = held.as_ref().map(|held| held.id().to_owned());\n    let placed = held.as_ref().map(|held| held.placed());\n    let body'),
 ('        let tries = Cell::new(0);\n        let run = || {','        let run = || {'),
 ('        let result = shards::retry_when_full(run, || collect(&store.join("u"), shards::critical_host_free_bytes(), context.stop), || { tries.set(tries.get() + 1); eprintln!("{}", message("fullRetry", &[("attempt", tries.get().to_string())])); }, None);', '''        let mut result = run();
        let mut tries = 0;
        let retries = shards::recovery()["outOfSpaceRetries"].as_i64().expect("out-of-space retries");
        while result.full && tries < retries {
            collect(&store.join("u"), shards::critical_host_free_bytes(), context.stop);
            if (context.stop)() { result = Run { code: 130, full: false }; break; }
            if context.compile {
                if let Some(placed) = placed.as_ref() {
                    let required = shards::critical_host_free_bytes();
                    let mut short = false;
                    for (kind, path) in [("target", &placed.target), ("build", &placed.build), ("temporary", &placed.temporaries)] {
                        match lanes::volume_bytes(path) {
                            Some((_, free)) if free >= required => {},
                            Some((_, free)) => { eprintln!("{}", message("retryVolumeShort", &[("kind", kind.to_owned()), ("free", free.to_string()), ("required", required.to_string())])); short = true; break; },
                            None => { eprintln!("{}", message("retryVolumeUnknown", &[("kind", kind.to_owned())])); short = true; break; },
                        }
                    }
                    if short { break; }
                }
            }
            if (context.stop)() { result = Run { code: 130, full: false }; break; }
            result = run();
            tries += 1;
            if result.full { eprintln!("{}", message("fullRetry", &[("attempt", tries.to_string())])); }
        }'''),
 ('    let placed = held.placed();\n    std::env::set_var("CARGO_TARGET_DIR", &placed.target);','    let placed = placed.as_ref().expect("held lane placement");\n    std::env::set_var("CARGO_TARGET_DIR", &placed.target);')])
(ticket/'cargo-retry-volume.patch').write_text(''.join(changes))
print('Staged retry-only exact-preimage patch; production unchanged.')
