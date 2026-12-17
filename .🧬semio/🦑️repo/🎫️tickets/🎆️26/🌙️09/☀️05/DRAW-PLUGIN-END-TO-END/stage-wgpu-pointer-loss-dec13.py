from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json,base64
r=Path(__file__).parent
capture=r/'🗑️generated/wgpu-pointer-loss-peer-dec13.zip';base='97bc5c871b0893585f6886deb93709d7b01387cb2e53f3ef0abdb272ca4b024b'
with ZipFile(capture) as z: raw=z.read('peer/'+base)
assert sha256(raw).hexdigest()==base
s=raw.decode();start='    canvas.addEventListener(\"pointermove\"';end='    canvas.addEventListener(\"wheel\"'
a=s.index(start);b=s.index(end,a)
old=s[a:b]
assert 'setPointerCapture' in old and 'pointerleave' in old and 'lostpointercapture' not in old
new='''    const activePointers = new Set<number>();
    const cancelledPointers = new Set<number>();
    const rememberCancellation = (event: PointerEvent): void => {
        if (event.pointerType === "touch") return;
        cancelledPointers.delete(event.pointerId);
        cancelledPointers.add(event.pointerId);
        if (cancelledPointers.size > 64) cancelledPointers.delete(cancelledPointers.values().next().value!);
    };
    canvas.addEventListener("pointermove", (event) => {
        if (event.pointerType === "touch" && !activePointers.has(event.pointerId)) return;
        if (!activePointers.has(event.pointerId) && event.buttons === 0) cancelledPointers.delete(event.pointerId);
        admit(browserFramePointerDomEvent(event, "pointermove"), performance.now());
    }, options);
    canvas.addEventListener("pointerdown", (event) => {
        const startedAt = performance.now();
        cancelledPointers.delete(event.pointerId);
        activePointers.add(event.pointerId);
        canvas.focus({ preventScroll: true });
        canvas.setPointerCapture(event.pointerId);
        admit(browserFramePointerDomEvent(event, "pointerdown"), startedAt);
    }, options);
    canvas.addEventListener("pointerup", (event) => {
        if (!activePointers.delete(event.pointerId)) return;
        admit(browserFramePointerDomEvent(event, "pointerup"), performance.now());
    }, options);
    canvas.addEventListener("pointercancel", (event) => {
        if (!activePointers.delete(event.pointerId)) return;
        rememberCancellation(event);
        admit(browserFramePointerDomEvent(event, "pointercancel"), performance.now());
    }, options);
    canvas.addEventListener("pointerleave", (event) => {
        if (event.pointerType === "touch" || cancelledPointers.has(event.pointerId)) return;
        if (activePointers.delete(event.pointerId)) rememberCancellation(event);
        admit(browserFramePointerDomEvent(event, "pointerleave"), performance.now());
    }, options);
    canvas.addEventListener("lostpointercapture", (event) => {
        if (!activePointers.delete(event.pointerId)) return;
        rememberCancellation(event);
        admit(browserFramePointerDomEvent(event, "pointercancel"), performance.now());
    }, options);
'''
s=s[:a]+new+s[b:]
meta={'base':base,'candidate':sha256(s.encode()).hexdigest()}
out=r/'🗑️generated/wgpu-pointer-loss-stage-dec13.zip'
with ZipFile(out,'w',ZIP_DEFLATED) as z:z.writestr('browser-host.ts',s);z.writestr('stage.json',json.dumps(meta))
(r/'🗑️generated/wgpu-pointer-loss-stage-dec13.json').write_text(json.dumps({'body':base64.b64encode(s.encode()).decode(),'meta':meta}))
print(out,json.dumps(meta))
