/** 📏️ Prepares independent mounted Copy size cases from the native Viewer law’s archives. */
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";

const [input, output, tag, option, ...extra] = process.argv.slice(2);
if (extra.length || (option !== undefined && option !== "--expect-cancel")) throw new Error("Unknown Viewer size case option");
const expectCancel = option === "--expect-cancel";
if (!input || !output || !tag || !/^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(tag)) throw new Error("Supply the native fixture directory, scenario output directory and run tag");
const limit = 1024 * 1024;
const localeSteps: { name: string; js: string; timeoutMs?: number }[] = JSON.parse(readFileSync(join(import.meta.dir, "process-actions-locale.json"), "utf8"));
const germanSettings = localeSteps.find(step => step.name.startsWith("L1 "));
if (!germanSettings) throw new Error("Missing labelled German Settings scenario");
const observeClipboard = `window.__sizeCopyWrites=[];Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{window.__sizeCopyWrites.push(text)}}});`;

for (const count of [200, 660]) {
  const name = `process-copy-${count}`;
  const archiveName = `${name}.semio-archive`;
  const archive = readFileSync(join(input, archiveName));
  const parsed = decodeDocumentArchiveBytes(archive);
  if (!parsed.parent_pack.length || !archive.equals(Buffer.from(encodeDocumentArchiveBytes(parsed)))) throw new Error(`${name}: expected a canonical document archive with a parent Pack`);
  const expected = readFileSync(join(input, `${name}.json`));
  const refusal = count === 660;
  if (expected.length <= 256 * 1024 || (expected.length > limit) !== refusal) throw new Error(`${name}: fixture does not exercise its byte range`);
  const steps = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(expected));
  if (!Array.isArray(steps) || steps.length !== count || steps.some((step, index) => step.id !== `s${String(index).padStart(4, "0")}` || step.label !== "\x01".repeat(256) || step.enabled !== false)) throw new Error(`${name}: unexpected clipboard timeline`);
  const digest = createHash("sha256").update(expected).digest("hex");
  const refusalVerdict = (message: string) => `const selector='[data-semio-transient-notice][data-notice-code="clipboard.copy.too-large"]';await h.until(()=>document.querySelector(selector)?.firstChild?.textContent===${JSON.stringify(message)},120000,'localized clipboard limit refusal missing');h.ok(window.__sizeCopyWrites.length===0,'oversized Copy wrote to the clipboard');const notice=document.querySelector(selector);const result={expectedSteps:${count},clipboardWrites:0,code:notice.getAttribute('data-notice-code'),message:notice.firstChild.textContent};notice.querySelector('button').click();await h.until(()=>!document.querySelector(selector),15000,'clipboard notice did not dismiss');return h.json(result);`;
  const copiedVerdict = `await h.until(()=>window.__sizeCopyWrites.length>0,120000,'large clipboard was not written');h.ok(window.__sizeCopyWrites.length===1,'expected exactly one clipboard write');const bytes=new TextEncoder().encode(window.__sizeCopyWrites[0]);const sha=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes)),b=>b.toString(16).padStart(2,'0')).join('');h.ok(bytes.length===${expected.length}&&sha==='${digest}','clipboard text differs from the native oracle');return h.json({expectedSteps:${count},bytes:bytes.length,sha});`;
  const englishVerdict = refusal ? refusalVerdict("The process is too large to copy.") : copiedVerdict;
  const germanVerdict = refusal ? refusalVerdict("Der Prozess ist zu groß zum Kopieren.") : copiedVerdict;
  const scenario = [
    { name: "wait for the initial document", js: "(async()=>'ready')()", until: "(async()=>String(window.__h&&window.__h.ready()))()", timeoutMs: 420000, settleMs: 2000 },
    { name: `VC size import ${count} step document`, js: "(async()=>{const h=window.__h;const before=window.__fileReq.length;await h.actions();await h.click('Import Document…');await h.until(()=>window.__fileReq.length>before,30000,'file request');return 'open'})()", timeoutMs: 60000, files: { selectorJs: "[...document.querySelectorAll('#__file-input')].pop()", paths: [`🗑️generated/${archiveName}`] } },
    { name: `VC size wait for ${count} imported steps`, js: `(async()=>{const h=window.__h;await h.actions();const view=await h.stepsNow(s=>s.n===${count}&&!/Loading document/.test(document.body.innerText),180000,'large imported document');return h.json(view)})()`, timeoutMs: 190000 },
    { name: "VC size mount Viewer and observe clipboard", js: `(async()=>{const h=window.__h;${observeClipboard}await h.panel('Artifact');h.find('Viewer').click();return 'viewer'})()`, until: "String(!document.querySelector('[role=combobox][aria-label=Example]')&&document.querySelectorAll('canvas').length>0)", timeoutMs: 180000 },
    { name: "VC size activate Viewer Copy", js: "(async()=>{await window.__h.click('Copy');return 'copy'})()", timeoutMs: 90000 },
    { name: refusal ? "VC size refuses without a clipboard write" : "VC size copies exact large text once", js: `(async()=>{const h=window.__h;${englishVerdict}})()`, timeoutMs: refusal ? 150000 : 130000 },
  ];
  if (!refusal && expectCancel) {
    scenario.splice(4, 0,
      { name: "VC size cancel an admitted Viewer Copy from its progress control", timeoutMs: 120000, js: `(async()=>{
const h=window.__h;
const applicable=()=>[...document.querySelectorAll('button[id*="framework.operation."][id$=".cancel"]')]
  .find(button=>/framework[.]operation[.][0-9a-f]{16}[.]cancel$/.test(button.id)
    && !button.disabled && (button.getAttribute('aria-label')||button.innerText).trim()==='Cancel'
    && document.getElementById(button.id.replace(/cancel$/, 'progress')));
h.ok(!applicable()&&window.__sizeCopyWrites.length===0,'unexpected prior progress or clipboard write');
const state=window.__sizeCopyCancel={id:null};
const observe=()=>{const control=applicable();if(control&&!state.id){state.id=control.id;control.click()}};
const observer=new MutationObserver(observe);
observer.observe(document.body,{subtree:true,childList:true,attributes:true});
try {
  await h.click('Copy');
  observe();
  await h.until(()=>state.id,90000,'no live Copy progress and cancellation control');
  return h.json(state);
} finally { observer.disconnect(); }
})()` },
      { name: "VC size cancelled Copy retires without writing", timeoutMs: 120000, js: `(async()=>{
const h=window.__h, state=window.__sizeCopyCancel;
h.ok(state?.id,'no admitted Copy was cancelled');
await h.until(()=>!document.getElementById(state.id),90000,'cancelled Copy did not retire');
await h.wait(1500);
h.ok(window.__sizeCopyWrites.length===0,'cancelled Copy wrote the clipboard');
return h.json({id:state.id,writes:window.__sizeCopyWrites.length});
})()` },
    );
  }
  scenario.push(
    { ...germanSettings, name: "VC size choose German via labelled Settings",
      until: "String(!!(window.__h.tabBtn('Einstellungen')||window.__h.find('Einstellungen')))", timeoutMs: 75000 },
    { name: "VC size activate localized Viewer Copy",
      js: "(async()=>{window.__sizeCopyWrites=[];await window.__h.click('Kopieren');return 'kopiert'})()", timeoutMs: 90000 },
    { name: refusal ? "VC size refuses without a clipboard write in German" : "VC size copies exact large text once in German",
      js: `(async()=>{const h=window.__h;${germanVerdict}})()`, timeoutMs: refusal ? 150000 : 130000 },
  );
  writeFileSync(join(output, `${tag}-viewer-copy-${count}.json`), JSON.stringify(scenario, null, 2) + "\n", { flag: "wx" });
}
