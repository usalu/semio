#!/usr/bin/env python3
"""🪦️ Isolate Viewer retirement with different read-only input combinations."""
from pathlib import Path

exec(Path("actions-lib.py").read_text())

click = "c.dispatchEvent(new MouseEvent('click',{bubbles:true}));"
keys = "for(const target of [c,document.activeElement||document.body,document.body])for(const key of ['Delete','Backspace'])target.dispatchEvent(new KeyboardEvent('keydown',{key,code:key,bubbles:true,cancelable:true}));"
wait()
step("Runtime diagnostics are armed", "h.ok(localStorage.getItem('SEMIO_RUNTIME_DIAGNOSTICS')==='1','runtime diagnostics unavailable');return 'armed'")
for case, input_events in (("plain", ""), ("canvas", click), ("keys", keys), ("canvas-and-keys", click + keys)):
    step(f"{case}: mount the Viewer", """
await h.panel('Artifact');h.find('Viewer').click();
await h.until(()=>!document.querySelector('[role=combobox][aria-label=Example]')&&document.querySelectorAll('canvas').length,80000,'Viewer mounted');
return 'viewer';
""", timeoutMs=100000)
    step(f"{case}: exercise the input variant", """
const c=document.querySelector('canvas');
h.ok(c,'Viewer canvas missing');
%s
await h.wait(2500);
h.ok(!document.querySelector('[role=combobox][aria-label=Example]'),'Viewer role changed');
return 'viewer';
""" % input_events)
    step(f"{case}: returning to Editor retires the Viewer", """
await h.panel('Artifact');
const since=performance.now();
h.find('Editor').click();
await h.until(()=>document.querySelector('[role=combobox][aria-label=Example]')&&document.querySelectorAll('canvas').length,80000,'Editor mounted');
const marks=name=>performance.getEntriesByName(name,'mark').filter(mark=>mark.detail?.pluginId==='process');
const start=await h.until(()=>marks('semio.session.predecessor.retiring').find(mark=>mark.startTime>=since),15000,'retirement start');
const end=await h.until(()=>marks('semio.instance.lifecycle.retired').find(mark=>mark.detail.instanceId===start.detail.instanceId&&mark.startTime>=start.startTime),25000,'same instance retirement completion');
return h.json({instanceId:start.detail.instanceId,elapsedMs:end.startTime-start.startTime});
""", timeoutMs=135000)
save("process-actions-viewer-close-diagnostic.json")
