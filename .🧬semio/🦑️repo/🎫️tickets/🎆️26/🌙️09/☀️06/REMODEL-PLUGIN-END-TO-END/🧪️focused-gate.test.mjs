import { test } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { validateFocusedEvidenceV1 } from "./📜️verify-remodel-local-site.mjs";
import gallery from "./🧫️gallery-acceptance.json" with { type: "json" };
const cameraNavigation = "Viewer camera navigation uses momentary buttons with keyboard support";
const hash = ch => ch.repeat(64);
const audit={candidateReceiptSha256:hash("a"),runtimeManifestSha256:hash("b"),core:{sha256:hash("c"),bytes:42,format:"split-gzip"}};
const origin="http://127.0.0.1:1234/", archiveSha256=hash("d");
const core={candidateReceiptSha256:audit.candidateReceiptSha256,runtimeManifestSha256:audit.runtimeManifestSha256,sha256:audit.core.sha256,browserRoute:{sha256:audit.core.sha256,bytes:42,split:true,contentType:"application/octet-stream"}};
const coldViewerPhotoPlanes = [0, 1].map(frame => ({ id: `cam-${frame}#picture`, meshId: `remodeling-picture-cam-${frame}` }));
const reports={
  fresh:{origin,browser:"chromium",mode:"sample gallery",errors:[],core,archiveSha256,steps:["Keyboard frame slider reached the first and last imported photos and their adjacent photos","Reconstructed, saved and downloaded the current sample archive"]},
  estimate:{origin,browser:"chromium",mode:"reconstructed model",errors:[],core,inputArchiveSha256:archiveSha256,steps:["Reopened saved reconstruction","Started, cancelled, retried and cancelled camera estimation while retaining the existing reconstruction"]},
  cold:{origin,browser:"chromium",mode:"reconstructed model",errors:[],core,inputArchiveSha256:archiveSha256,steps:["Reopened saved reconstruction","Four independent camera and photo visibility combinations in Viewer","Several distinct 3D images in a fresh Viewer","Selected Viewer camera images match labelled figure originals",cameraNavigation],coldViewerPhotoPlanes,coldViewerDistinctPayloads:2,coldViewerCapturePixels:[0,1,2].map(frame=>({frame,camera:`cam-${frame}#picture`,meanAbsoluteError:1,textureFile:`viewer-frame-${frame}.png`,textureSha256:hash("f"),originalSha256:hash("a")}))},
  walk:{origin,browser:"chromium",mode:"reconstructed model",errors:[],core,inputArchiveSha256:archiveSha256,steps:["Reopened saved reconstruction","Arrow keys moved focus between adjacent photos and Space opened the focused photo","Hovered without changing selection, then selected and reopened all 24 shots","Every selected shot exposes a camera position edit control"]},
  pagination:{origin,browser:"chromium",mode:"sample gallery",errors:[],core,steps:gallery.steps},
  editor:{origin,browser:"chromium",mode:"reconstructed model",errors:[],core,inputArchiveSha256:archiveSha256,photoPlanes:["cam-1#picture","cam-2#picture"],steps:["Reopened saved reconstruction","Keyboard selection and return to the same photo","Four camera and photo visibility combinations","Multiple independently identified photo planes with camera outlines hidden"]},
  assembly:{origin,browser:"chromium",errors:[],core,steps:["Editor picked and highlighted remodeling-instance:a","Editor shares four definitions across thirteen occurrences and switches geometry independently","Editor exported current assembly as GLB with four definitions and thirteen occurrences","Viewer picked and highlighted remodeling-instance:b","A portable backup reopened the same shared assembly in a fresh Editor and Viewer"]}
};
for (const group of Object.keys(reports)) test(`focused ${group} requires authentic and complete evidence`,()=>{
 const options={group,audit,origin,archiveSha256};assert.doesNotThrow(()=>validateFocusedEvidenceV1(reports[group],options));
 assert.throws(()=>validateFocusedEvidenceV1({...reports[group],origin:"http://evil/"},options));
 assert.throws(()=>validateFocusedEvidenceV1({...reports[group],core:{...core,sha256:hash("e")}},options));
 assert.throws(()=>validateFocusedEvidenceV1({...reports[group],steps:[]},options));
 if(group==="cold")assert.throws(()=>validateFocusedEvidenceV1({...reports[group],coldViewerCapturePixels:[{frame:0,camera:"cam-0#picture",meanAbsoluteError:99}]},options));
 if(group==="cold")assert.throws(()=>validateFocusedEvidenceV1({...reports[group],coldViewerCapturePixels:reports.cold.coldViewerCapturePixels.map(row=>({...row,textureSha256:undefined}))},options));
 if(group==="pagination")for(const omitted of gallery.steps)assert.throws(()=>validateFocusedEvidenceV1({...reports[group],steps:gallery.steps.filter(step=>step!==omitted)},options));
 if(["cold","estimate","walk","editor"].includes(group))assert.throws(()=>validateFocusedEvidenceV1({...reports[group],inputArchiveSha256:hash("e")},options));
});

test("pagination requests preview inspection along with camera-prior and paging", async () => {
  const { readFile } = await import("node:fs/promises");
  const Ajv = createRequire(import.meta.url)("ajv");
  assert.equal(new Ajv().validate({type:"object",required:["group","arguments","steps"],additionalProperties:false,properties:{group:{const:"pagination"},arguments:{type:"array",minItems:3,uniqueItems:true,items:{type:"string"}},steps:{type:"array",minItems:3,uniqueItems:true,items:{type:"string"}}}},gallery),true);
  const verifier = await readFile(new URL("./📜️verify-remodel-local-site.mjs", import.meta.url), "utf8");
  const args = verifier.match(/pagination:\s*(\["--paginate-gallery"[^\]]+\])/u);
  assert.ok(args);
  assert.deepEqual(JSON.parse(args[1]), gallery.arguments);
});

test("focused camera names come from the filename even when gallery cards show status", async () => {
  const { readFile } = await import("node:fs/promises");
  const { parseFragment } = await import("parse5");
  const markup = '<button title="Courtyard &amp; roof.jpg" aria-current="true"><span>Courtyard &amp; roof.jpg</span><span>Blurred</span></button>';
  const [card, quickAction] = parseFragment(markup.replace("</button>", '</button><button aria-label="Exclude Courtyard &amp; roof.jpg">Exclude</button>')).childNodes;
  assert.ok(quickAction);
  assert.equal(quickAction.attrs.some(attribute => attribute.name === "title"), false);
  const title = card.attrs.find(attribute => attribute.name === "title").value;
  const visible = card.childNodes.map(label => label.childNodes[0].value).join(" ");
  assert.equal(title, "Courtyard & roof.jpg");
  assert.notEqual(title, visible);
  const journey = await readFile(new URL("./📜️shot-workspace.mjs", import.meta.url), "utf8");
  assert.ok(journey.includes('gallery.getByRole("list").locator("button[title]")'));
  assert.match(journey, /const name = await card\.getAttribute\("title"\)/);
  assert.match(journey, /toHaveAttribute\("title", chosen\)/);
});

test("cold Viewer requires a camera navigation keyboard witness", () => {
  const { steps } = reports.cold;
  assert.ok(steps.includes(cameraNavigation));
  assert.throws(() => validateFocusedEvidenceV1({...reports.cold,steps:steps.filter(step => step !== cameraNavigation)}, {group:"cold",audit,origin,archiveSha256}));
});

test("cold Viewer requires distinct simultaneous photo planes, even when every step is recorded", () => {
  const options = { group:"cold", audit, origin, archiveSha256 };
  for (const evidence of [
    { coldViewerPhotoPlanes: undefined },
    { coldViewerPhotoPlanes: [coldViewerPhotoPlanes[0]], coldViewerDistinctPayloads: 1 },
    { coldViewerPhotoPlanes: [coldViewerPhotoPlanes[0], coldViewerPhotoPlanes[0]] },
    { coldViewerPhotoPlanes: [coldViewerPhotoPlanes[0], { ...coldViewerPhotoPlanes[1], meshId: coldViewerPhotoPlanes[0].meshId }] },
    { coldViewerDistinctPayloads: 1 },
  ]) {
    assert.throws(() => validateFocusedEvidenceV1({ ...reports.cold, ...evidence }, options), /photo-plane evidence/);
  }
});
