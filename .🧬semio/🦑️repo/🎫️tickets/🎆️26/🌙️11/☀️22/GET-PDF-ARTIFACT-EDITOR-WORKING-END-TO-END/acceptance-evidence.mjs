import {validCompressedAttachmentCohort, reconcileCompressedAttachment} from "./compressed-attachment-evidence.mjs";
import { validSpoken } from "./form-choice-spoken-evidence.mjs";
import { createHash } from "node:crypto";
import { lstat, readFile } from "node:fs/promises";
import { join } from "node:path";
import { validCropJourney } from "./pdf-crop-document-witness.mjs";
import { splitStartupWitness } from "./split-startup-witness.mjs";
import { compareThumbnail } from "./thumbnail-witness.mjs";
import { validateCommentsPagination } from "./comments-pagination-evidence.mjs";
import { validateInheritedForm } from "./inherited-form-evidence.mjs";
import { validatePacedExport } from "./paced-export-evidence.mjs";
import accessibilityFields from "./accessibility-field-journey-vectors.json" with { type: "json" };
import ordinaryArtifacts from "./ordinary-attachment-artifacts.schema.json" with { type: "json" };

const journeys = new Set([
  "thumbnail-journey.ts", "sweep-startup-transfer.ts", "sweep-reload-large.ts", "sweep-repeat-restore.ts", "sweep-wide-edit.ts",
  "sweep-wave3.ts", "static-reconnect.ts", "sweep-batch2.ts",
  "probe-large-cancel.ts", "pdf-pane-journey.ts", "sweep-removal.ts",
  "compressed-attachment-journey.ts", "acro-widget-journey.ts", "inherited-form-journey.ts", "radio-unison-journey.ts", "multiselect-journey.ts", "sweep-persistence.ts", "sweep-image-extraction.ts", "paced-export-journey.ts", "png-repeat-journey.ts", "svg-paced-journey.ts", "print-frame-journey.ts", "sweep-attachments-draft.ts", "sweep-attachment-boundary.ts", "attachment-reference-journey.ts", "sweep-bookmark-expansion.ts", "sweep-accessibility-fields.ts", "sweep-page-organization-draft.ts", "find-replace-journey.ts", "find-layer-journey.ts", "sweep-file-privacy.ts", "protected-open.ts", "sweep-annotations.ts", "comments-pagination-journey.ts", "sweep-merge-pages-draft.ts",
]);
const isObject = value => value !== null && typeof value === "object" && !Array.isArray(value);
const nonempty = value => typeof value === "string" && value.trim().length > 0;
const ordinaryProof = value => isObject(value) && Object.keys(value).length === 2 &&
  Number.isSafeInteger(value.bytes) && value.bytes >= 0 && value.bytes <= 16 * 1024 * 1024 &&
  typeof value.sha256 === "string" && /^[a-f0-9]{64}$/u.test(value.sha256);
const sameProof = (a,b) => a.bytes === b.bytes && a.sha256 === b.sha256;
function validOrdinaryArtifacts(value) {
  const names = ordinaryArtifacts.required;
  return isObject(value) && Object.keys(value).length === names.length &&
    names.every(name => ordinaryProof(value[name])) &&
    sameProof(value.original,value.initialDownload) && sameProof(value.added,value.reopenedDownload);
}

function compareEvidence(job, value) {
  const match = /^(compare|compare-status)-(en|de)$/u.exec(job.name);
  if (!match || job.args?.length !== 1 || job.args[0] !== "compare-" + match[2] ||
      (job.env?.PDF_EXPECT_COMPARE_STATUS === "1") !== (match[1] === "compare-status") || !Array.isArray(value)) return false;
  const [, mode, locale] = match;
  const status = mode === "compare-status";
  const labels = locale === "en"
    ? { changed: "Text changed", added: "Page added", same: "The text of both documents is the same.", pending: "Comparing…" }
    : { changed: "Text geändert", added: "Seite hinzugefügt", same: "Der Text beider Dokumente ist gleich.", pending: "Vergleich läuft…" };
  const names = [
    ...(status ? ["comparison announces bounded work and retires its status"] : []),
    "comparison names the changed word and the added page, as difflib does",
    "activating a difference highlights it on the page",
    ...(status ? ["comparison announces bounded work and retires its status"] : []),
    "comparing a document with itself reports no difference",
  ].map(name => locale + ": " + name).concat(locale + " compare: no console errors beyond known noise");
  if (value.length !== names.length || value.some((row, i) => row?.step !== names[i] || row.pass !== true || !isObject(row.evidence))) return false;
  const changed = value[status ? 1 : 0].evidence, same = value[status ? 4 : 2].evidence, consoleRow = value.at(-1).evidence;
  if (typeof changed.report !== "string" || ![labels.changed, labels.added, "brown", "red"].every(text => changed.report.includes(text)) ||
      typeof changed.difflib !== "string" || !["brown", "red", "replace", "insert"].every(text => changed.difflib.includes(text)) ||
      typeof same.report !== "string" || !same.report.includes(labels.same) ||
      !Array.isArray(consoleRow.faults) || consoleRow.faults.length !== 0 || !Array.isArray(consoleRow.intended)) return false;
  if (status) for (const [index, file] of [[0, "earlier.pdf"], [3, "later.pdf"]]) {
    const evidence = value[index].evidence;
    if (evidence.file !== file || evidence.absentAtStart !== true || evidence.retired !== true ||
        !Array.isArray(evidence.observed) || evidence.observed.length === 0 ||
        !evidence.observed.every(row => isObject(row) && row.count === 1 && row.idleMessage === false) ||
        !evidence.observed.some(row => row.text === labels.pending && row.visible === true && (row.live === "polite" || row.role === "status"))) return false;
  }
  return true;
}

/** 🧾️ Validates the actual evidence shape for the exact planned browser job. */
export function validateJobEvidence(job, value) {
  if (!isObject(job) || !nonempty(job.name) || !nonempty(job.script)) return { pass:false, reason:"invalid-job" };
  if (job.script === "compressed-attachment-journey.ts") return validCompressedAttachmentCohort(job,value) ? {pass:true,kind:"journey",entries:12} : {pass:false,reason:"invalid-compressed-attachment-evidence"};
  if (job.script === "sweep-wave3.ts" && job.name.startsWith("compare")) {
    return compareEvidence(job, value) ? {pass:true,kind:"journey",entries:value.length} : {pass:false,reason:"invalid-comparison-evidence"};
  }
  if (job.script === "multiselect-journey.ts") {
    const locale=job.args?.[0],row=value?.[0],e=row?.evidence,c=value?.[1],states=[[1],[1,2],[0,1,2],[0,2],[2],[]];
    const proof=(x,indices)=>x&&JSON.stringify(x.indices)===JSON.stringify(indices)&&JSON.stringify(x.rasterSelected)===JSON.stringify(indices)&&JSON.stringify(x.values)===JSON.stringify(indices.map(i=>['same','same','other'][i]))&&JSON.stringify(x.readers)===JSON.stringify(['pypdf','pymupdf'])&&Number.isSafeInteger(x.bytes)&&x.bytes>0&&/^[a-f0-9]{64}$/u.test(x.sha256);
    const valid=['en','de'].includes(locale)&&job.args.length===1&&job.name==='multiselect-'+locale&&Array.isArray(value)&&value.length===2&&row.step===locale+': multiselect positions and appearance'&&row.pass===true&&e?.phase==='complete'&&e.error===''&&e.opened===true&&e.reopened===true&&proof(e.fixture,[])&&Array.isArray(e.steps)&&e.steps.length===6&&e.steps.every((x,i)=>x.file===locale+'-multiselect-'+i+'.pdf'&&proof(x,states[i])&&validSpoken(x.spoken,['First','Second','Third'],states[i],'multiple',locale))&&e.selectedReopened?.file===locale+'-multiselect-selected-reopened.pdf'&&proof(e.selectedReopened,[1,2])&&e.resaved?.file===locale+'-multiselect-reopened.pdf'&&proof(e.resaved,[])&&c?.step===locale+' multiselect: no console errors beyond known noise'&&c.pass===true&&Array.isArray(c.evidence?.faults)&&c.evidence.faults.length===0;
    return valid?{pass:true,kind:'journey',entries:2}:{pass:false,reason:'invalid-multiselect-evidence'};
  }
  if (job.script === "radio-unison-journey.ts") {
    const locale=job.args?.[0], row=value?.[0], e=row?.evidence, c=value?.[1];
    const proof=(x,unison,states)=>x && x.unison===unison && JSON.stringify(x.states)===JSON.stringify(states) && JSON.stringify(x.readers)===JSON.stringify(['pypdf','pymupdf']) && Number.isSafeInteger(x.bytes) && x.bytes>0 && /^[a-f0-9]{64}$/u.test(x.sha256);
    const valid=['en','de'].includes(locale)&&job.args.length===1&&job.name==='radio-unison-'+locale&&Array.isArray(value)&&value.length===2&&row.step===locale+': radio widget identity and unison'&&row.pass===true&&e?.phase==='complete'&&e.error===''&&Array.isArray(e.cases)&&e.cases.length===2&&e.cases.every((x,i)=>{const u=i===1,k=u?'unison':'single',prefix=locale+'-radio-'+k, both=['/Shared','/Shared'],first=['/Shared','/Off'],second=['/Off','/Shared'];return x.kind===k&&Array.isArray(x.spoken)&&x.spoken.length===2&&x.spoken.every((rows,j)=>validSpoken(rows,[locale==='en'?'Shared (option 1)':'Shared (Option 1)',locale==='en'?'Shared (option 2)':'Shared (Option 2)'],u?[0,1]:j===0?[1]:[0],'radio',locale))&&proof(x.fixture,u,u?both:first)&&Array.isArray(x.proofs)&&x.proofs.length===2&&x.proofs[0].file===prefix+'-'+(u?'both':'second')+'-2.pdf'&&proof(x.proofs[0],u,u?both:second)&&x.proofs[1].file===prefix+'-'+(u?'both':'first')+'-1.pdf'&&proof(x.proofs[1],u,u?both:first)&&x.reopened?.file===prefix+'-reopened.pdf'&&proof(x.reopened,u,u?both:first)})&&c?.step===locale+' radio unison: no console errors beyond known noise'&&c.pass===true&&Array.isArray(c.evidence?.faults)&&c.evidence.faults.length===0;
    return valid?{pass:true,kind:'journey',entries:2}:{pass:false,reason:'invalid-radio-unison-evidence'};
  }
  if (job.script === "print-frame-journey.ts") {
    const locale=job.args?.[0],row=value?.[0],e=row?.evidence,c=value?.[1],proof=x=>Number.isSafeInteger(x?.bytes)&&x.bytes>0&&/^[a-f0-9]{64}$/u.test(x.sha256);
    const valid=['en','de'].includes(locale)&&job.args.length===1&&job.name==='print-frame-'+locale&&Array.isArray(value)&&value.length===2&&row.step===locale+': stubbed print host preparation'&&row.pass===true&&e?.phase==='complete'&&e.error===''&&e.boundary==='stubbed-host-preparation'&&e.opened===true&&e.cleaned===true&&e.calls===1&&e.count===2&&e.fixture?.pages===2&&proof(e.fixture)&&proof(e.page0)&&proof(e.page1)&&e.page0.index===0&&e.page1.index===1&&e.page0.sha256!==e.page1.sha256&&c?.step===locale+' print preparation: no console errors beyond known noise'&&c.pass===true&&Array.isArray(c.evidence?.faults)&&c.evidence.faults.length===0;
    return valid?{pass:true,kind:'journey',entries:2}:{pass:false,reason:'invalid-print-frame-evidence'};
  }
  if (job.script === "svg-paced-journey.ts") {
    const locale=job.args?.[0], row=value?.[0],e=row?.evidence,c=value?.[1],proof=x=>Number.isSafeInteger(x?.bytes)&&x.bytes>0&&/^[a-f0-9]{64}$/u.test(x.sha256);
    const valid=['en','de'].includes(locale)&&job.args.length===1&&job.name==='svg-paced-'+locale&&Array.isArray(value)&&value.length===2&&row.step===locale+': paced SVG export'&&row.pass===true&&e?.phase==='complete'&&e.error===''&&e.opened===true&&e.fixture?.pages===2&&proof(e.fixture)&&proof(e.stack)&&proof(e.picks)&&JSON.stringify(e.picks.names)===JSON.stringify(['page-2.svg','page-1.svg','page-2-2.svg'])&&Array.isArray(e.picks.entriesSha256)&&e.picks.entriesSha256.length===3&&e.picks.entriesSha256.every(x=>/^[a-f0-9]{64}$/u.test(x))&&e.picks.entriesSha256[0]===e.picks.entriesSha256[2]&&e.picks.entriesSha256[0]!==e.picks.entriesSha256[1]&&c?.step===locale+' paced SVG: no console errors beyond known noise'&&c.pass===true&&Array.isArray(c.evidence?.faults)&&c.evidence.faults.length===0;
    return valid?{pass:true,kind:'journey',entries:2}:{pass:false,reason:'invalid-svg-paced-evidence'};
  }
  if (job.script === "png-repeat-journey.ts") {
    const locale = job.args?.[0], row = value?.[0], e = row?.evidence, c = value?.[1];
    const proof = x => Number.isSafeInteger(x?.bytes) && x.bytes > 0 && /^[a-f0-9]{64}$/u.test(x.sha256);
    const valid = ['en','de'].includes(locale) && job.args.length === 1 && job.name === 'png-repeat-' + locale && Array.isArray(value) && value.length === 2 && row.step === locale + ': repeated PNG export' && row.pass === true && e?.phase === 'complete' && e.error === '' && e.opened === true && e.fixture?.pages === 2 && proof(e.fixture) && proof(e.result) && JSON.stringify(e.result.entries) === JSON.stringify(['page-2.png','page-1.png','page-2-2.png']) && Array.isArray(e.result.pixels) && e.result.pixels.length === 3 && e.result.pixels.every(p => Array.isArray(p) && p.length === 3 && Number.isSafeInteger(p[0]) && p[0] > 0 && Number.isSafeInteger(p[1]) && p[1] > 0 && /^[a-f0-9]{64}$/u.test(p[2])) && JSON.stringify(e.result.pixels[0]) === JSON.stringify(e.result.pixels[2]) && JSON.stringify(e.result.pixels[0]) !== JSON.stringify(e.result.pixels[1]) && c?.step === locale + ' repeated PNG export: no console errors beyond known noise' && c.pass === true && Array.isArray(c.evidence?.faults) && c.evidence.faults.length === 0;
    return valid ? {pass:true,kind:'journey',entries:2} : {pass:false,reason:'invalid-png-repeat-evidence'};
  }
  if (job.script === "paced-export-journey.ts") {
    const locale = job.args?.[0];
    const valid = job.args?.length === 1 && job.name === "paced-export-" + locale &&
      validatePacedExport(locale, value) && Array.isArray(value[1].evidence.intended);
    return valid ? { pass:true, kind:"journey", entries:2 } : { pass:false, reason:"invalid-paced-export-evidence" };
  }
  if (job.script === "inherited-form-journey.ts") {
    const locale = job.args?.[0];
    const valid = job.args?.length === 1 && job.name === "inherited-form-" + locale &&
      validateInheritedForm(locale, value) && Array.isArray(value[1].evidence.intended);
    return valid ? { pass:true, kind:"journey", entries:2 } : { pass:false, reason:"invalid-inherited-form-evidence" };
  }
  if (job.script === "comments-pagination-journey.ts") {
    const locale = job.args?.[0];
    const valid = job.args?.length === 1 && job.name === "comments-pagination-" + locale &&
      validateCommentsPagination(locale, value) && Array.isArray(value[1].evidence.intended);
    return valid ? { pass:true, kind:"journey", entries:2 } : { pass:false, reason:"invalid-comments-pagination-evidence" };
  }
  if (job.script === "sweep-accessibility-fields.ts") {
    const locale = job.args?.[0], row = value?.[0], detail = row?.evidence, consoleRow = value?.[1];
    const proof = (record, expected) => isObject(record) && isObject(record.fields) &&
      Object.keys(record.fields).length === Object.keys(expected).length &&
      Object.entries(expected).every(([key, text]) => record.fields[key] === text) &&
      Array.isArray(record.readers) && record.readers.length === 2 && record.readers[0] === "pypdf" && record.readers[1] === "MuPDF" &&
      Number.isSafeInteger(record.bytes) && record.bytes > 0 && /^[a-f0-9]{64}$/u.test(record.sha256 ?? "");
    const valid = ["en", "de"].includes(locale) && job.args.length === 1 && job.name === "accessibility-fields-" + locale &&
      Array.isArray(value) && value.length === 2 && row?.step === locale + ": accessibility title, language and alternative text save and reopen" &&
      row.pass === true && !detail?.error && detail?.reopened === true && /^pdf\.accessibility(?:-\d+)?$/u.test(detail.window ?? "") &&
      proof(detail.source, accessibilityFields.source) && proof(detail.saved, accessibilityFields[locale]) && detail.source.sha256 !== detail.saved.sha256 &&
      consoleRow?.step === locale + " accessibility fields: no console errors beyond known noise" && consoleRow.pass === true &&
      Array.isArray(consoleRow.evidence?.faults) && consoleRow.evidence.faults.length === 0 && Array.isArray(consoleRow.evidence.intended);
    return valid ? { pass:true, kind:"journey", entries:2 } : { pass:false, reason:"invalid-accessibility-field-evidence" };
  }
  if (job.script === "find-layer-journey.ts") {
    const locale=job.args?.[0], row=value?.[0], e=row?.evidence, c=value?.[1], one=locale==="en"?"1 match":"1 Treffer",zero=locale==="en"?"No matches":"Keine Treffer";
    const ids=["default-visible","toggled-visible","include-hidden"],expected=[{A:"CHANGED A",B:"MARK B"},{A:"MARK A",B:"CHANGED B"},{A:"CHANGED A",B:"CHANGED B"}];
    const proof=(x,stage,layers)=>isObject(x)&&x.stage===stage&&JSON.stringify(x.readers)===JSON.stringify(["pypdf","pymupdf"])&&x.layers?.A===layers.A&&x.layers?.B===layers.B&&Object.keys(x.layers??{}).length===2&&Number.isSafeInteger(x.bytes)&&x.bytes>0&&/^[a-f0-9]{64}$/u.test(x.sha256??"");
    const singleProof=(x,stage,text)=>isObject(x)&&x.stage===stage&&JSON.stringify(x.readers)===JSON.stringify(["pypdf","pymupdf"])&&x.text===text&&Number.isSafeInteger(x.bytes)&&x.bytes>0&&/^[a-f0-9]{64}$/u.test(x.sha256??"");
    const valid=["en","de"].includes(locale)&&job.args.length===1&&job.name==="find-layer-"+locale&&Array.isArray(value)&&value.length===2&&row?.step===locale+": Find Replace optional-content visibility"&&row.pass===true&&e?.phase==="complete"&&e.error===""&&proof(e.source,"source",{A:"MARK A",B:"MARK B"})&&Array.isArray(e.cases)&&e.cases.length===3&&e.cases.every((x,i)=>x.id===ids[i]&&x.visible===one&&proof(x.proof,ids[i],expected[i]))&&e.cases[1].before===one&&e.cases[1].after===zero&&JSON.stringify(e.cases[1].layerStates)===JSON.stringify(locale==="en"?["A (hidden)","B (shown)"]:["A (ausgeblendet)","B (sichtbar)"])&&e.singleCount===(locale==="en"?"2 matches":"2 Treffer")&&e.singleFirst===(locale==="en"?"1 of 2":"1 von 2")&&e.singleSecond===(locale==="en"?"2 of 2":"2 von 2")&&singleProof(e.singleSource,"source","target first target last")&&singleProof(e.single,"result","target first  last")&&singleProof(e.singleReopened,"result","target first  last")&&c?.step===locale+" find layer: no console errors beyond known noise"&&c.pass===true&&Array.isArray(c.evidence?.faults)&&c.evidence.faults.length===0&&Array.isArray(c.evidence?.intended);
    return valid?{pass:true,kind:"journey",entries:2}:{pass:false,reason:"invalid-find-layer-evidence"};
  }
  if (job.script === "attachment-reference-journey.ts") {
    const locale=job.args?.[0], row=value?.[0], e=row?.evidence, c=value?.[1];
    const notice=locale==="en"?"This attachment is used by an annotation, bookmark, or document action.":"Dieser Anhang wird von einer Anmerkung, einem Lesezeichen oder einer Dokumentaktion verwendet.";
    const proof=(x,stage,names)=>isObject(x)&&x.stage===stage&&JSON.stringify(x.readers)===JSON.stringify(["pypdf","pymupdf"])&&Array.isArray(x.names)&&x.names.length===names.length&&new Set(x.names).size===names.length&&names.every(n=>x.names.includes(n))&&x.heldHex==="68656c643a206578616374206279746573"&&x.attachmentReference===true&&Number.isSafeInteger(x.bytes)&&x.bytes>0&&/^[a-f0-9]{64}$/u.test(x.sha256??"");
    const valid=["en","de"].includes(locale)&&job.args.length===1&&job.name==="attachment-reference-"+locale&&Array.isArray(value)&&value.length===2&&row?.step===locale+": referenced attachment removal"&&row.pass===true&&e?.phase==="complete"&&e.error===""&&e.notice===notice&&proof(e.source,"source",["held.txt","sibling.txt"])&&proof(e.saved,"removed",["held.txt"])&&proof(e.reopened,"removed",["held.txt"])&&c?.step===locale+" attachment reference: no console errors beyond known noise"&&c.pass===true&&Array.isArray(c.evidence?.faults)&&c.evidence.faults.length===0&&Array.isArray(c.evidence?.intended);
    return valid?{pass:true,kind:"journey",entries:2}:{pass:false,reason:"invalid-attachment-reference-evidence"};
  }
  if (job.script === "sweep-attachment-boundary.ts") {
    const locale = job.args?.[0], row = value?.[0], detail = row?.evidence, consoleRow = value?.[1];
    const proof = (v, count) => isObject(v) && JSON.stringify(v.readers) === JSON.stringify(["pymupdf", "pypdf"]) && v.longKeyBytes === 513 && v.descriptionBytes === 605 && v.attachmentCount === count && Number.isSafeInteger(v.bytes) && v.bytes > 0 && /^[a-f0-9]{64}$/u.test(v.sha256 ?? "");
    const valid = ["en", "de"].includes(locale) && job.args.length === 1 && job.name === "attachment-boundary-" + locale && Array.isArray(value) && value.length === 2 && row?.step === locale + ": attachment boundary isolation and custody" && row.pass === true && detail?.phase === "complete" && !detail.error && detail.guard === true && detail.added === true && Number.isSafeInteger(detail.rows?.long) && Number.isSafeInteger(detail.rows?.short) && detail.rows.long >= 0 && detail.rows.short >= 0 && detail.rows.long !== detail.rows.short && proof(detail.source, 2) && proof(detail.readers, 3) && detail.source.sha256 !== detail.readers.sha256 && detail.bytes === detail.readers.bytes && detail.download?.bytes === 7 && detail.download?.sha256 === "65f5b7d56cc4866afba4ea4d75745696ca497817035933bee5f816559fc582e5" && consoleRow?.step === locale + " attachment boundary: no console errors beyond known noise" && consoleRow.pass === true && Array.isArray(consoleRow.evidence?.faults) && consoleRow.evidence.faults.length === 0 && Array.isArray(consoleRow.evidence?.intended);
    return valid ? { pass:true, kind:"journey", entries:2 } : { pass:false, reason:"invalid-attachment-boundary-evidence" };
  }
  if (job.script === "sweep-bookmark-expansion.ts") {
    const locale=job.args?.[0], row=value?.[2], detail=row?.evidence;
    const specs=[['closed','source',-1,['Prior']],['leaf','source',0,[]],['closed','nested',-2,['Prior','Nested']],['leaf','nested',1,['Nested']]];
    const valid=['en','de'].includes(locale) && job.args.length===1 && job.name==='bookmark-expansion-'+locale && Array.isArray(value) && value.length===3 && ['closed','leaf'].every((kind,i)=>value[i]?.step===locale+' bookmark '+kind+': no console errors beyond known noise' && value[i].pass===true && Array.isArray(value[i].evidence?.faults) && value[i].evidence.faults.length===0 && Array.isArray(value[i].evidence.intended)) && row?.step===locale+': saved bookmark nesting preserves expansion' && row.pass===true && detail?.phase==='complete' && !detail.error && Array.isArray(detail.proofs) && detail.proofs.length===4 && specs.every(([kind,stage,count,children],i)=>{const v=detail.proofs[i];return v?.case===kind && v.stage===stage && v.count===count && JSON.stringify(v.children)===JSON.stringify(children) && JSON.stringify(v.readers)===JSON.stringify(['pymupdf','pypdf']) && Number.isSafeInteger(v.bytes) && v.bytes>0 && /^[a-f0-9]{64}$/u.test(v.sha256??'');}) && detail.proofs[0].sha256!==detail.proofs[2].sha256 && detail.proofs[1].sha256!==detail.proofs[3].sha256;
    return valid ? {pass:true,kind:'journey',entries:3} : {pass:false,reason:'invalid-bookmark-expansion-evidence'};
  }
  if (job.script === "thumbnail-journey.ts") {
    const reference = [
      { color:"red", bounds:[0.1, 0.15, 0.4, 0.4], occupancy:0.075 },
      { color:"blue", bounds:[0.6, 0.65, 0.9, 0.9], occupancy:0.075 },
      { color:null, bounds:null, occupancy:0 },
    ];
    const valid = job.name === "thumbnail" && job.args?.join(",") === "en,de" &&
      Array.isArray(value) && value.length === 4 &&
      ["en", "de"].every((language, index) => {
        const row = value[index * 2], console = value[index * 2 + 1], detail = row?.evidence;
        return row?.step === language + ": decoded thumbnails match the independent PDF raster" && row.pass === true &&
          detail?.phase === "complete" && detail.sha256 === "08dc44121185c6f2e2aabdf9834e9bddee2db42d8996b6c62a9b7f025ba1d45a" &&
          Array.isArray(detail.images) && detail.images.length === reference.length &&
          detail.images.every((image, offset) => {
            const expected = reference[offset], position = offset + 1, title = language === "en" ? "Page" : "Seite";
            return image?.position === position && typeof image.label === "string" &&
              image.label.startsWith(title + " " + position + " / 3") && image.width === 96 && image.height === 96 &&
              Number.isSafeInteger(image.marked) && image.marked >= 0 && image.marked <= 9216 &&
              image.occupancy === image.marked / 9216 && image.interiorMismatch === 0 &&
              Number.isSafeInteger(image.edgeNeutral) && image.edgeNeutral >= 0 && image.edgeNeutral <= image.marked &&
              (expected.color !== null || image.marked === 0) && compareThumbnail(image, expected);
          }) &&
          console?.step === language + " thumbnails: no console errors beyond known noise" && console.pass === true &&
          Array.isArray(console.evidence?.faults) && console.evidence.faults.length === 0;
      });
    return valid ? { pass:true, kind:"journey", entries:4 } : { pass:false, reason:"invalid-thumbnail-observation" };
  }
  if (job.script === "sweep-startup-transfer.ts") {
    const row = value?.[0], detail = row?.evidence, capture = detail?.opened;
    const recorded = capture?.totals?.workerWireBytes;
    const routes = capture?.routes;
    const workerBytes = Array.isArray(routes) && routes.every(route => Number.isSafeInteger(route?.wireBytes) &&
      route.wireBytes >= 0 && typeof route.cached === "boolean")
      ? routes.reduce((bytes, route) => route.target === "worker" && route.done === "complete" && !route.cached
        ? bytes + route.wireBytes : bytes, 0)
      : 0;
    const valid = job.name === "startup" && job.args?.length === 0 && Array.isArray(value) && value.length === 1 &&
      row?.step === "Cold startup and first PDF open recorded" && row.pass === true &&
      Number.isSafeInteger(detail?.bootMs) && detail.bootMs >= 0 &&
      Number.isSafeInteger(detail?.openedMs) && detail.openedMs >= detail.bootMs &&
      Array.isArray(detail?.faults) && detail.faults.length === 0 &&
      Number.isSafeInteger(recorded) && recorded > 0 && workerBytes === recorded &&
      detail?.splitOwner?.pass === true && splitStartupWitness(capture).pass;
    return valid ? { pass:true, kind:"journey", entries:1 } : { pass:false, reason:"invalid-startup-observation" };
  }
  if (job.script === "sweep-reload-large.ts") {
    const specs = {"1200k":{"minBytes":1100000,"maxBytes":1300000,"images":6,"sampleSha256":"080369f4d7f3d6bacac1fba6efe18b71b6639e362b4838e4d64ca1056b9cea96"},"3m":{"minBytes":2800000,"maxBytes":3100000,"images":15,"sampleSha256":"ab10d506bb7cf778b73bfeb4511e1e1293fb72c774e2dcb396f9173dd0939533"},"8m":{"minBytes":7800000,"maxBytes":8300000,"images":41,"sampleSha256":"1bae17b9c8213ecd9c748d13d5ec1b44f7e51e8f191406e9b9fce0780dbcb5ec"}};
    const size = job.args?.[0], spec = specs[size];
    if (!spec || job.args.length !== 1 || job.name !== "large-" + size || !Array.isArray(value) || value.length !== 1)
      return {pass:false,reason:"invalid-large-job"};
    const row = value[0], detail = row?.evidence, proof = detail?.saved?.witness, source = proof?.source, saved = proof?.saved;
    const hash = value => typeof value === "string" && /^[a-f0-9]{64}$/u.test(value);
    if (row?.step !== "reload " + size + ": opens after a reload with the edit, takes another and saves" || row.pass !== true ||
        !isObject(detail) || detail.size !== size || detail.phase !== "complete" || detail.edit !== true || detail.opensWithEdit !== true || detail.furtherEdit !== true ||
        !Number.isSafeInteger(detail.largestStored) || detail.largestStored <= 0 || !isObject(detail.storedBytesAfterReload) ||
        !Object.values(detail.storedBytesAfterReload).some(bytes => Number.isSafeInteger(bytes) && bytes > 0) ||
        !Array.isArray(detail.refused) || detail.refused.length !== 0 || !Array.isArray(detail.faults) || detail.faults.length !== 0 ||
        detail.saved?.ok !== true || !isObject(proof) || proof.schema !== "semio.pdf.reload-large.evidence/v1" || proof.fixture !== size ||
        JSON.stringify(proof.markers) !== JSON.stringify(["Edit one", "Edit two"]) || JSON.stringify(proof.readers) !== JSON.stringify(["pymupdf", "pypdf"]) ||
        !isObject(source) || source.pages !== 1 || source.images !== spec.images || source.sampleSha256 !== spec.sampleSha256 ||
        !Number.isSafeInteger(source.bytes) || source.bytes < spec.minBytes || source.bytes > spec.maxBytes || source.bytes !== detail.fileBytes || !hash(source.sha256) ||
        !isObject(saved) || saved.pages !== 1 || !Number.isSafeInteger(saved.bytes) || saved.bytes <= 0 || !hash(saved.sha256) || saved.sha256 === source.sha256)
      return {pass:false,reason:"invalid-large-evidence"};
    return {pass:true,kind:"journey",entries:1};
  }
  if (job.script === "acro-widget-journey.ts") {
    const locale = job.args?.[0];
    if (!["en", "de"].includes(locale) || job.args.length !== 1 || job.name !== "forms-" + locale || !Array.isArray(value) || value.length !== 4)
      return {pass:false,reason:"invalid-forms-job"};
    const [edit, off, on, reopened] = value;
    const proof = (entry, state) => isObject(entry) && entry.ok === true && typeof entry.output === "string" && entry.output.trim() === "pymupdf+pypdf Grace " + state + " checkbox states render distinctly";
    if (edit?.step !== locale + ": canvas widget to Object field, undo and redo" || edit.pass !== true ||
        edit.evidence?.initial !== "Ada" || edit.evidence?.undo !== "Ada" || edit.evidence?.redo !== "Grace" ||
        off?.step !== locale + ": saved text and non-Yes checkbox verified" || off.pass !== true || !proof(off.evidence, "Off") ||
        on?.step !== locale + ": checkbox restores non-Yes on-state" || on.pass !== true || !proof(on.evidence, "Approved") ||
        reopened?.step !== locale + ": reopen preserves edited form" || reopened.pass !== true || reopened.evidence?.reopenedText !== "Grace" ||
        typeof reopened.evidence?.notice !== "string" || !reopened.evidence.notice.includes("file-opened") || !proof(reopened.evidence.proof, "Approved"))
      return {pass:false,reason:"invalid-forms-evidence"};
    return {pass:true,kind:"journey",entries:4};
  }
  if (["sweep-attachments-draft.ts", "sweep-page-organization-draft.ts"].includes(job.script)) {
    const locale = job.args?.[0], attachment = job.script === "sweep-attachments-draft.ts";
    const prefix = attachment ? "attachments" : "page-organization";
    if (!["en", "de"].includes(locale) || job.args.length !== 1 || job.name !== prefix + "-" + locale || !Array.isArray(value) || value.length !== 2)
      return {pass:false,reason:"invalid-optional-job-or-journey"};
    const row = value[0], detail = row?.evidence, consoleRow = value[1];
    const expectedStep = locale + (attachment ? ": attachment panel inspect download add remove and restore" : ": public page organization survives Save and reopen");
    const expectedConsole = locale + (attachment ? " attachment panel: no console errors beyond known noise" : " page organization: no console errors beyond known noise");
    const fields = attachment ? ["source", "inspected", "download", "added", "removed", "reloaded", "priorChanged", "reopened", "reopenedDownload"] : ["source", "extracted", "moved", "removed", "restored", "reopened"];
    const outputs = attachment ? ["both PDF readers agree on source", "download bytes match original.bin", "both PDF readers agree on added", "both PDF readers agree on removed", "both PDF readers agree on removed", "download bytes match added.bin"] : ["both PDF readers agree on source", "both PDF readers agree on extracted", "both PDF readers agree on moved", "both PDF readers agree on removed", "both PDF readers agree on removed", "both PDF readers agree on removed"];
    if (row?.step !== expectedStep || row.pass !== true || !isObject(detail) || fields.some(field => detail[field] !== true) ||
        detail.phase !== "complete" || detail.error !== "" || (attachment && (!validOrdinaryArtifacts(detail.artifacts) || typeof detail.reopenNotice !== "string" || !detail.reopenNotice.startsWith("shell.documentTransfer.file-opened|"))) || !Array.isArray(detail.details) || detail.details.length !== outputs.length ||
        outputs.some((output, index) => typeof detail.details[index] !== "string" || !detail.details[index].includes(output)) ||
        consoleRow?.step !== expectedConsole || consoleRow.pass !== true || !isObject(consoleRow.evidence) ||
        !Array.isArray(consoleRow.evidence.faults) || consoleRow.evidence.faults.length !== 0)
      return {pass:false,reason:"invalid-or-failing-optional-journey"};
    return {pass:true,kind:"journey",entries:2};
  }
  if (job.script === "sweep-merge-pages-draft.ts") {
    const locale = job.args?.[0];
    if (!["en","de"].includes(locale) || job.args.length !== 1 || job.name !== "merge-pages-" + locale || !Array.isArray(value) || value.length !== 2)
      return {pass:false,reason:"invalid-merge-job"};
    const row = value[0], detail = row?.evidence, consoleRow = value[1];
    const output = stage => "both independent PDF readers agree on " + stage + " page order, text and media boxes";
    const history = job.env?.PDF_MERGE_HISTORY === "1";
    const stages = history ? ["merged", "target", "merged", "merged"] : ["merged", "merged"];
    if (row?.step !== locale + ": public PDF page merge survives Save and reopen" || row.pass !== true || !isObject(detail) ||
        !["source","target","opened","picker","merged","reopened"].every(key => detail[key] === true) ||
        detail.beforeCurrent !== 2 || detail.beforeTotal !== 3 || detail.mergedTotal !== 5 || detail.reopenedTotal !== 5 ||
        detail.phase !== "complete" || detail.error !== "" || !Array.isArray(detail.details) || detail.details.length !== stages.length + 1 ||
        !detail.details.every(text => typeof text === "string") ||
        detail.details[0].trim().replace(/\r\n/g, "\n") !== output("target") + "\n" + output("source") ||
        !stages.every((stage, index) => detail.details[index + 1].trim() === output(stage)) ||
        (history && (detail.historyRequested !== true || detail.undone !== true || detail.redone !== true)) ||
        consoleRow?.step !== locale + " page merge: no console errors beyond known noise" || consoleRow.pass !== true ||
        !isObject(consoleRow.evidence) || !Array.isArray(consoleRow.evidence.faults) || consoleRow.evidence.faults.length !== 0)
      return {pass:false,reason:"invalid-merge-evidence"};
    return {pass:true,kind:"journey",entries:2};
  }
  if (job.script === "sweep-image-extraction.ts") {
    const locale = job.args?.[0];
    if (!["en", "de"].includes(locale) || job.args.length !== 1 || job.name !== "extraction-" + locale || !Array.isArray(value) || value.length !== 2)
      return {pass:false,reason:"invalid-extraction-job-or-journey"};
    const row = value[0], detail = row?.evidence, consoleRow = value[1];
    if (row?.step !== locale + ": mounted image extraction preserves both source images" || row.pass !== true || !isObject(detail) ||
        detail.locale !== locale || detail.fixtureVerified !== true || detail.opened !== true || detail.buttonVisible !== true ||
        detail.downloaded !== true || detail.name !== (locale === "en" ? "images.zip" : "bilder.zip") || detail.oraclePass !== true ||
        typeof detail.oracleOutput !== "string" || !detail.oracleOutput.includes("both independently extracted PDF images preserved and decoded") ||
        detail.phase !== "complete" || detail.error !== "" ||
        consoleRow?.step !== locale + " image extraction: no console errors beyond known noise" || consoleRow.pass !== true ||
        !isObject(consoleRow.evidence) || !Array.isArray(consoleRow.evidence.faults) || consoleRow.evidence.faults.length !== 0)
      return {pass:false,reason:"invalid-or-failing-extraction-verdict"};
    return {pass:true,kind:"journey",entries:2};
  }
  if (job.script === "sweep-annotations.ts") {
    const locale = job.name === "annotations-en" ? "en" : job.name === "annotations-de" ? "de" : undefined;
    if (!locale || job.args?.length !== 1 || job.args[0] !== (locale === "en" ? "create" : "create-de") ||
        job.env?.PDF_STATIC_CREATE_ANNOTATIONS !== "1" || !Array.isArray(value) || value.length !== 6) {
      return {pass:false,reason:"invalid-annotations-job"};
    }
    const prefix = locale === "de" ? "de " : "";
    const steps = ["create-annotation rail: all 8 kinds add a text-layer row","create-annotation: undo removes, redo restores",
      "create-annotation: invalid kind refused with alert","create-annotation: saved file in pymupdf/pypdf",
      "create-annotation: reopen shows annotations","create-annotation: reopened export in pymupdf/pypdf"];
    if (!value.every((row,index) => row?.pass === true && row.step === prefix + steps[index] && isObject(row.evidence))) {
      return {pass:false,reason:"invalid-annotations-results"};
    }
    const [create,history,invalid,saved,reopened,exported] = value.map(row => row.evidence);
    const kinds = ["highlight","underline","strikeOut","squiggly","ink","linkUri","linkPage","note"];
    const oracle = item => typeof item.oracle === "string" && /(?:^|\n)ORACLE OK create present(?:\r?\n|$)/u.test(item.oracle);
    if (create.before !== 5 || !Array.isArray(create.log) || create.log.length !== kinds.length ||
        !kinds.every((kind,index) => create.log[index]?.name === kind && create.log[index].grew === 1 && create.log[index].covered === false) ||
        history.count !== 13 || history.afterUndo !== 12 || history.afterRedo !== 13 ||
        !Array.isArray(invalid.alerts) || !invalid.alerts.some(alert => typeof alert === "string" && alert.startsWith("alert|")) ||
        typeof reopened.notice !== "string" || !reopened.notice.startsWith("shell.documentTransfer.file-opened|") ||
        reopened.rows !== 13 || reopened.reopenedNote !== 1 || !oracle(saved) || !oracle(exported)) {
      return {pass:false,reason:"invalid-annotations-evidence"};
    }
    return {pass:true,kind:"journey",entries:6};
  }
  if (job.script === "protected-open.ts") {
    const locale = job.env?.PDF_PROTECTED_STATIC_LOCALE;
    if (!["en","de"].includes(locale) || job.name !== "protected-open-" + locale || job.args?.length !== 0 ||
        !Array.isArray(value) || value.length !== 4) return {pass:false,reason:"invalid-protected-open-job"};
    const names = ["encrypted-aes256","encrypted-rc4"];
    const readback = names.every((name,index) => {
      const retried = value[index * 2], cancelled = value[index * 2 + 1], verified = retried?.evidence?.verified;
      return retried?.pass === true && retried.step === locale + ": " + name + " refuses a wrong password and opens after retry" &&
        retried.evidence?.source === name + ".pdf" && retried.evidence.retry === true &&
        verified?.passwordRequired === true && verified.pages === 1 && typeof verified.sha256 === "string" &&
        /^[0-9a-f]{64}$/u.test(verified.sha256) && Array.isArray(verified.readers) && verified.readers.length === 2 &&
        verified.readers[0] === "pypdf" && verified.readers[1] === "PyMuPDF" &&
        cancelled?.pass === true && cancelled.step === locale + ": " + name + " cancels and preserves the current document" &&
        cancelled.evidence?.source === name + ".pdf" && cancelled.evidence.preserved === true;
    });
    return readback ? {pass:true,kind:"journey",entries:4} : {pass:false,reason:"invalid-protected-open-evidence"};
  }
  if (job.script === "sweep-file-privacy.ts") {
    const row = value?.[0], detail = row?.evidence, network = detail?.network;
    if (job.name !== "privacy" || job.args?.length !== 0 || !Array.isArray(value) || value.length !== 1 ||
        row?.step !== "neutral PDF open edit save has no observed nonlocal or unsafe requests" || row.pass !== true ||
        !isObject(detail) || Object.keys(detail).sort().join(",") !== "contextCloseFailed,coverage,network,readers" ||
        detail.coverage !== "page and page-attached dedicated worker CDP request events only" ||
        detail.readers !== "pypdf and PyMuPDF" || detail.contextCloseFailed !== false || !isObject(network) ||
        Object.keys(network).sort().join(",") !== "counts,disallowed,dropped,malformed,observationErrors,total,workers" ||
        !Number.isSafeInteger(network.workers) || network.workers < 1 ||
        !Number.isSafeInteger(network.total) || network.total < 1 || network.total > 20000 ||
        !["disallowed","dropped","malformed","observationErrors"].every(key => network[key] === 0) || !isObject(network.counts)) {
      return {pass:false,reason:"invalid-privacy-observation"};
    }
    const counts = Object.entries(network.counts);
    if (counts.some(([key,count]) => !/^(?:page|worker):(?:site|local-resource):safe$/u.test(key) ||
        !Number.isSafeInteger(count) || count < 1 || count > network.total) ||
        counts.reduce((total,[,count]) => total + count, 0) !== network.total) {
      return {pass:false,reason:"invalid-privacy-request-counts"};
    }
    return {pass:true,kind:"journey",entries:1};
  }
  if (journeys.has(job.script)) {
    if (!Array.isArray(value) || value.length===0) return { pass:false, reason:"empty-or-invalid-journey" };
    if (!value.every(row=>isObject(row) && nonempty(row.step) && typeof row.pass==="boolean" && row.pass===true))
      return { pass:false, reason:"invalid-or-failing-journey-verdict" };
    if (job.script === "sweep-batch2.ts" && job.name.startsWith("previews-")) {
      const locale = job.name.slice("previews-".length);
      if (!job.args?.includes("crop-" + locale) || !validCropJourney(value, locale)) {
        return {pass:false,reason:"invalid-crop-preview-evidence"};
      }
    }
    if (job.script === "sweep-wide-edit.ts" && ["save-plain","save-stamped"].includes(job.name)) {
      const plain = job.name === "save-plain", mode = plain ? "plain" : "numbered", detail = value[1]?.evidence;
      const expected = plain ? "an unedited 200-page document reopens and exports after reload"
        : "one edit with 200 operations: the document comes back after a reload";
      if (value.length !== 2 || value[0].step !== "thumbnail navigation stays available on the 200-page document" ||
          value[1].step !== expected || !isObject(detail) || detail.reopened !== true ||
          detail.stamped !== true || detail.unstamped !== plain || detail.pageCount !== 200 ||
          ![detail.openMs,detail.stampMs,detail.openAfterReloadMs].every(ms => Number.isSafeInteger(ms) && ms >= 0) ||
          ![detail.fileBeforeReload,detail.fileAfterReload].every(file => {
            const checked = file?.verified;
            return file?.ok === true && Number.isSafeInteger(file.elapsedMs) && file.elapsedMs >= 0 &&
              checked?.mode === mode && checked.pages === 200 && Number.isSafeInteger(checked.bytes) && checked.bytes > 0 &&
              typeof checked.sha256 === "string" && /^[0-9a-f]{64}$/u.test(checked.sha256) && Array.isArray(checked.readers) &&
              checked.readers.length === 2 && checked.readers[0] === "pypdf" && checked.readers[1] === "PyMuPDF";
          })) return {pass:false,reason:"invalid-wide-save-evidence"};
    }
    if (job.script === "find-replace-journey.ts") {
      const locale = job.args?.[0], row = value[0], detail = row?.evidence, consoleRow = value[1];
      if (!["en", "de"].includes(locale) || job.args.length !== 1 || job.name !== "find-replace-" + locale ||
          value.length !== 2 || row.step !== locale + ": Find navigation, case sensitivity, Replace and Replace All survive export and reopen" ||
          detail?.phase !== "complete" || detail.live !== "polite" ||
          !["fixture", "single", "all", "reopened"].every(key => typeof detail[key]?.sha256 === "string" && /^[a-f0-9]{64}$/u.test(detail[key].sha256) && detail[key]?.pages?.length === 3) ||
          consoleRow?.step !== locale + " find and replace: no console errors beyond known noise" || consoleRow.evidence?.faults?.length !== 0)
        return {pass:false,reason:"invalid-find-replace-evidence"};
    }
    if (job.script === "sweep-repeat-restore.ts") {
      const fixture = job.args?.[0];
      if (!/^(900k|1200k|3m|8m)$/u.test(fixture ?? "") || job.args.length !== 1 || job.name !== "repeat-" + fixture) {
        return {pass:false,reason:"invalid-repeat-job"};
      }
      const cycles = value.filter(row => row.step === "repeat " + fixture + ": two edits survive two reloads and both Saves preserve images");
      const evidence = cycles[0]?.evidence;
      const expected = "reload-" + fixture + ".pdf";
      if (cycles.length !== 1 || !isObject(evidence) || evidence.expectedFilename !== expected ||
          evidence.firstSuggestedFilename !== expected || evidence.secondSuggestedFilename !== expected) {
        return {pass:false,reason:"invalid-repeat-filename-evidence"};
      }
    }
    return {pass:true,kind:"journey",entries:value.length};
  }
  if (job.script==="pages-browser-engines.ts") {
    const engine=job.args?.[0], locale=job.env?.PDF_BROWSER_LOCALES;
    if (!["chromium","webkit"].includes(engine) || !["en-US","de-DE"].includes(locale)) return {pass:false,reason:"invalid-engine-job"};
    if (!Array.isArray(value) || value.length!==1 || !isObject(value[0])) return {pass:false,reason:"invalid-engine-report"};
    const row=value[0], d=row.details;
    if (row.engine!==engine || row.pass!==true || !isObject(d) || d.locale!==locale ||
        !isObject(d.readiness) || d.readiness.semioOsReady!=="stdio-pdf-1-7" ||
        typeof d.readiness.lang!=="string" || !d.readiness.lang.startsWith(locale.slice(0,2)) ||
        d.painted!==true || !Array.isArray(d.faults) || d.faults.length!==0 ||
        !Array.isArray(d.violations) || d.violations.length!==0 || d.interactionError!=="" ||
        d.previewDecorative!==true) return {pass:false,reason:"invalid-or-failing-engine-verdict"};
    return {pass:true,kind:"engine",entries:1};
  }
  if (job.script==="pages-firefox-native.mjs") {
    if (!isObject(value) || value.ready!=="stdio-pdf-1-7" || value.painted!==true ||
        value.typedTitle!=="Firefox edit" || value.restoredTitle!==value.typedTitle ||
        !Number.isSafeInteger(value.checkpointCount) || value.checkpointCount<1)
      return {pass:false,reason:"invalid-or-failing-firefox-report"};
    return {pass:true,kind:"firefox",entries:1};
  }
  return {pass:false,reason:"unsupported-job-script"};
}

async function boundArtifacts(entries) {
  for (const [parent, name, proof] of entries) {
    const path = join(parent, name);
    const [parentInfo, info] = await Promise.all([lstat(parent), lstat(path)]);
    if (!parentInfo.isDirectory() || !info.isFile() || info.size !== proof.bytes || info.size > 16 * 1024 * 1024) return false;
    const bytes = await readFile(path);
    if (bytes.length !== proof.bytes || createHash("sha256").update(bytes).digest("hex") !== proof.sha256) return false;
  }
  return true;
}

async function boundOrdinaryArtifacts(directory,locale,proofs) {
  const folder=join(directory,"attachments-"+locale);
  const items=[[folder,"attachment-source.pdf",proofs.source],[folder,"original.bin",proofs.original],[folder,"added.bin",proofs.added],
    [directory,locale+"-original.bin",proofs.initialDownload],[directory,locale+"-attachments-added.pdf",proofs.addedSave],
    [directory,locale+"-attachments-removed.pdf",proofs.removedSave],[directory,locale+"-attachments-reloaded.pdf",proofs.reloadSave],
    [directory,locale+"-reopened-added.bin",proofs.reopenedDownload]];
  for(const [parent,name,proof] of items){
    const path=join(parent,name),dir=await lstat(parent,{bigint:true}),before=await lstat(path,{bigint:true});
    if(!dir.isDirectory()||!before.isFile()||before.size!==BigInt(proof.bytes))return false;
    const bytes=await readFile(path),after=await lstat(path,{bigint:true}),endDir=await lstat(parent,{bigint:true});
    if(!after.isFile()||!endDir.isDirectory()||["dev","ino","mode","size","mtimeNs","ctimeNs"].some(key=>before[key]!==after[key])||
       ["dev","ino","mode","mtimeNs","ctimeNs"].some(key=>dir[key]!==endDir[key])||
       bytes.length!==proof.bytes||createHash("sha256").update(bytes).digest("hex")!==proof.sha256)return false;
  }
  return true;
}

/** 📂️ Reads a job's own non-symlink evidence file and fails closed on missing or malformed data. */
export async function readJobEvidence(groupDirectory, job) {
  if (!isObject(job) || typeof job.name!=="string" || !/^[A-Za-z0-9][A-Za-z0-9_-]*$/.test(job.name))
    return {pass:false,reason:"invalid-job-name"};
  const file=journeys.has(job.script) ? "journey.json" :
    ["pages-browser-engines.ts","pages-firefox-native.mjs"].includes(job.script) ? "results.json" : undefined;
  if (!file) return {pass:false,reason:"unsupported-job-script"};
  const directory=join(groupDirectory,job.name), target=join(directory,file);
  try {
    const [group,jobDir,document]=await Promise.all([lstat(groupDirectory),lstat(directory),lstat(target)]);
    if (!group.isDirectory() || !jobDir.isDirectory() || !document.isFile()) return {pass:false,reason:"invalid-evidence-path"};
    const bytes=await readFile(target);
    const value=JSON.parse(bytes.toString("utf8"));
    const validation=validateJobEvidence(job,value);
    if (validation.pass && job.script === "compressed-attachment-journey.ts") {
      try { await reconcileCompressedAttachment(directory); }
      catch { return {pass:false,reason:"invalid-compressed-attachment-artifact"}; }
    }
    if (validation.pass && job.script === "multiselect-journey.ts") {
      const prefix=job.args[0]+'-multiselect-',e=value[0].evidence,files=[[directory,prefix+'input.pdf',e.fixture],...e.steps.map(x=>[directory,x.file,x]),[directory,e.selectedReopened.file,e.selectedReopened],[directory,e.resaved.file,e.resaved]];if(!await boundArtifacts(files))return {pass:false,reason:'invalid-multiselect-artifact'};
    }
    if (validation.pass && job.script === "radio-unison-journey.ts") {
      const files=[];for(const row of value[0].evidence.cases){const prefix=job.args[0]+'-radio-'+row.kind;files.push([directory,prefix+'-input.pdf',row.fixture],...row.proofs.map(p=>[directory,p.file,p]),[directory,row.reopened.file,row.reopened]);}
      if(!await boundArtifacts(files))return {pass:false,reason:'invalid-radio-unison-artifact'};
    }
    if (validation.pass && job.script === "print-frame-journey.ts") {
      const prefix=job.args[0]+'-print-',e=value[0].evidence;if(!await boundArtifacts([[directory,prefix+'input.pdf',e.fixture],[directory,prefix+'0.svg',e.page0],[directory,prefix+'1.svg',e.page1]]))return {pass:false,reason:'invalid-print-frame-artifact'};
    }
    if (validation.pass && job.script === "svg-paced-journey.ts") {
      const prefix=job.args[0]+'-svg-',e=value[0].evidence;if(!await boundArtifacts([[directory,prefix+'input.pdf',e.fixture],[directory,prefix+'stack.svg',e.stack],[directory,prefix+'picks.zip',e.picks]]))return {pass:false,reason:'invalid-svg-paced-artifact'};
    }
    if (validation.pass && job.script === "png-repeat-journey.ts") {
      const prefix = job.args[0] + '-png-repeat', detail = value[0].evidence;
      if (!await boundArtifacts([[directory,prefix+'.pdf',detail.fixture],[directory,prefix+'.zip',detail.result]])) return {pass:false,reason:'invalid-png-repeat-artifact'};
    }
    if (validation.pass && job.script === "paced-export-journey.ts") {
      const prefix = job.args[0] + "-paced";
      const detail = value[0].evidence;
      const files = [[directory, prefix + "-input.pdf", detail.fixture], [directory, prefix + ".txt", detail.text], [directory, prefix + ".zip", detail.images]];
      if (!await boundArtifacts(files)) return { pass:false, reason:"invalid-paced-export-artifact" };
    }
    if (validation.pass && job.script === "inherited-form-journey.ts") {
      const prefix = "inherited-form-" + job.args[0];
      const detail = value[0].evidence;
      const files = [[directory, prefix + "-input.pdf", detail.fixture], [directory, prefix + ".pdf", detail.saved], [directory, prefix + "-reopened.pdf", detail.resaved]];
      if (!await boundArtifacts(files)) return { pass:false, reason:"invalid-inherited-form-artifact" };
    }
    if (validation.pass && job.script === "comments-pagination-journey.ts") {
      const fixture = value[0].evidence.fixture;
      if (!await boundArtifacts([[directory, job.args[0] + "-comments.pdf", fixture]])) {
        return { pass:false, reason:"invalid-comments-pagination-artifact" };
      }
    }
    if (validation.pass && job.script === "sweep-accessibility-fields.ts") {
      const locale = job.args[0], detail = value[0].evidence;
      const entries = [[directory, locale + "-accessible-source.pdf", detail.source], [directory, locale + "-accessible-saved.pdf", detail.saved]];
      if (!await boundArtifacts(entries)) return { pass:false, reason:"invalid-accessibility-field-artifact" };
    }
    if (validation.pass && job.script === "find-layer-journey.ts") {
      const locale=job.args[0],e=value[0].evidence,entries=[[directory,"find-layer-source.pdf",e.source],...e.cases.map(x=>[directory,locale+"-find-layer-"+x.id+".pdf",x.proof]),[directory,"find-single-source.pdf",e.singleSource],[directory,locale+"-find-single-empty.pdf",e.single],[directory,locale+"-find-single-empty-reopened.pdf",e.singleReopened]];
      if (!await boundArtifacts(entries)) return {pass:false,reason:"invalid-find-layer-artifact"};
    }
    if (validation.pass && job.script === "sweep-attachments-draft.ts") {
      if (!await boundOrdinaryArtifacts(directory,job.args[0],value[0].evidence.artifacts)) return {pass:false,reason:"invalid-ordinary-attachment-artifact"};
    }
    if (validation.pass && job.script === "attachment-reference-journey.ts") {
      const locale=job.args[0], e=value[0].evidence;
      const entries=[[join(directory,"attachment-reference-"+locale),"source.pdf",e.source],[directory,locale+"-attachment-reference.pdf",e.saved],[directory,locale+"-attachment-reference-reopened.pdf",e.reopened]];
      if (!await boundArtifacts(entries)) return {pass:false,reason:"invalid-attachment-reference-artifact"};
    }
    if (validation.pass && job.script === "sweep-attachment-boundary.ts") {
      const locale=job.args[0], detail=value[0].evidence;
      const entries=[[join(directory,"boundary-"+locale),"source.pdf",detail.source],[directory,locale+"-boundary.pdf",detail.readers],[directory,locale+"-boundary-short.bin",detail.download]];
      if (!await boundArtifacts(entries)) return {pass:false,reason:"invalid-attachment-boundary-artifact"};
    }
    if (validation.pass && job.script === "sweep-bookmark-expansion.ts") {
      const locale=job.args[0], proofs=value[2].evidence.proofs;
      const entries=[[join(directory,'bookmark-'+locale),'closed.pdf',proofs[0]],[join(directory,'bookmark-'+locale),'leaf.pdf',proofs[1]],[directory,locale+'-bookmark-closed.pdf',proofs[2]],[directory,locale+'-bookmark-leaf.pdf',proofs[3]]];
      if (!await boundArtifacts(entries)) return {pass:false,reason:'invalid-bookmark-expansion-artifact'};
    }
    return {...validation,file,sha256:createHash("sha256").update(bytes).digest("hex")};
  } catch (error) {
    return {pass:false,reason:error?.code==="ENOENT" ? "missing-evidence" : error instanceof SyntaxError ? "invalid-json" : "unreadable-evidence"};
  }
}
