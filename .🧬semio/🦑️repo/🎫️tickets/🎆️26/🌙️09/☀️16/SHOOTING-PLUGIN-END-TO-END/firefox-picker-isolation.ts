import { strict as assert } from "node:assert";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { withStockFirefoxBidiV1 } from "../../../🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/firefox-bidi.ts";

const file = process.argv[2];
assert(file?.startsWith("/"), "Pass an absolute path to the Forest GLB");
const bytes = await readFile(file);
assert.equal(bytes.length, 86112);
const expected = createHash("sha256").update(bytes).digest("hex");
const html = `<!doctype html><meta charset="utf-8"><button id="open">Open</button><script>
window.trace=[];window.begin=(attached)=>{const i=document.createElement('input');i.type='file';i.accept='.glb';
 if(attached){i.hidden=true;document.body.append(i)}
 const mark=(kind,detail={})=>window.trace.push({kind,time:performance.now(),connected:i.isConnected,...detail});
 const settle=async(files)=>{mark('settle',{count:files.length});i.onchange=null;i.oncancel=null;i.remove();if(files.length){mark('arrayBuffer-start',{name:files[0].name,size:files[0].size});try{const b=await files[0].arrayBuffer();const h=await crypto.subtle.digest('SHA-256',b);mark('arrayBuffer-complete',{size:b.byteLength,sha256:[...new Uint8Array(h)].map(x=>x.toString(16).padStart(2,'0')).join('')})}catch(e){mark('read-error',{error:String(e)})}}};
 i.onchange=()=>{mark('change',{count:i.files.length});void settle(Array.from(i.files))};i.oncancel=()=>{mark('cancel');void settle([])};
 mark('click');try{i.click()}catch(e){mark('click-error',{error:String(e)});void settle([])}
};document.querySelector('#open').onclick=()=>window.begin(new URL(location.href).searchParams.get('attached')==='1');</script>`;
const server = createServer((_req, res) => { res.writeHead(200, { "content-type": "text/html" }); res.end(html); });
await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
try {
  const address = server.address(); assert(address && typeof address !== "string");
  await withStockFirefoxBidiV1(async browser => {
    await browser.command("session.subscribe", { events: ["input.fileDialogOpened"] });
    const context = (await browser.command("browsingContext.getTree", {})).contexts[0].context;
    const failures: string[] = [];
    for (const attached of [false, true]) {
      await browser.command("browsingContext.navigate", { context, url: `http://127.0.0.1:${address.port}/?attached=${Number(attached)}`, wait: "complete" });
      const offset = browser.events.length;
      await browser.command("input.performActions", { context, actions: [{ type: "pointer", id: "picker", parameters: { pointerType: "mouse" }, actions: [{ type: "pointerMove", x: 30, y: 18 }, { type: "pointerDown", button: 0 }, { type: "pointerUp", button: 0 }] }] });
      const until = Date.now() + 10000; let event: any;
      while (!event && Date.now() < until) { event = browser.events.slice(offset).find(e => e.method === "input.fileDialogOpened" && e.params?.context === context); if (!event) await new Promise(resolve => setTimeout(resolve, 50)); }
      if (!event?.params?.element?.sharedId) { failures.push(`${attached}: chooser event missing`); continue; }
      await browser.command("input.setFiles", { context, element: { sharedId: event.params.element.sharedId }, files: [file] });
      let trace: any[] = []; const deadline = Date.now() + 15000;
      while (Date.now() < deadline) {
        const answer = await browser.command("script.evaluate", { expression: "JSON.stringify(window.trace)", target: { context }, awaitPromise: true, resultOwnership: "none" });
        assert.equal(answer.type, "success"); trace = JSON.parse(answer.result.value);
        if (trace.some(row => row.kind === "arrayBuffer-complete" || row.kind === "read-error")) break;
        await new Promise(resolve => setTimeout(resolve, 50));
      }
      console.log(JSON.stringify({ attached, trace }));
      const read = trace.find(row => row.kind === "arrayBuffer-complete");
      if (!read || read.size !== bytes.length || read.sha256 !== expected) failures.push(`${attached}: selected bytes did not reach the consumer`);
    }
    assert.deepEqual(failures, []);
  });
} finally { await new Promise<void>(resolve => server.close(() => resolve())); }
