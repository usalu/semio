import {dirname,join} from "node:path";import {fileURLToPath} from "node:url";import {strict as assert} from "node:assert";
const ticket=dirname(fileURLToPath(import.meta.url));
const file="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs";
const source=await Bun.file(file).text();
const anchor='            match step{PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)if progress!=empty=>{match archive_wait_effect';
assert.equal(source.split(anchor).length,2,"ladder branch changed");
const diagnostic=`            if matches!(unit,MaintenanceUnit::Stage(14)|MaintenanceUnit::Pressure(14))&&semio_framework_trace::runtime_diagnostics_enabled(){
                if let PluginLifecycleStep::AwaitingInput{reason}=&step{
                    static REPLACEMENT_WAITS:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
                    let count=REPLACEMENT_WAITS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
                    if count%1024==0{eprintln!("[TRACE] replacement wait count={} reason={} loan={:?} local={:?} context={:?} fuel={} yield={} cancel={} {} trail={}",count,reason,loan,grant,cx.retained_grant(),cx.fuel_remaining(),cx.should_yield(),cx.is_cancelled(),self.shared().ladder_ref().document_load_diagnostic(grant),trail_text());}
                }
            }
`;
assert.match(source,/let step=match\(unit,step\).*funded archive or replacement phase awaits/);
const line=source.split("\n").find(x=>x.startsWith(anchor));assert.ok(line);const patch="*** Begin Patch\n*** Update File: "+file+"\n@@\n-"+line+"\n"+diagnostic.trimEnd().split("\n").map(x=>"+"+x).join("\n")+"\n+"+line+"\n*** End Patch\n";
await Bun.write(join(ticket,"replacement-wait-trace.guarded.patch"),patch);
console.log("trace staged after exact wait classification; every 1024th wait, independent of archive watchdog");
