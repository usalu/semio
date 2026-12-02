import { test } from "node:test";
import assert from "node:assert/strict";
import { deadlineMs, reactEvidence, reactJourneyEvidence, runId, wgpuEvidence } from "./🔍️watch-evidence.mjs";

test("fresh named React evidence must pass both hover directions and clear", () => {
  const summary={label:"canonical-react-new",ok:true}, hover={graphToPreview:true,previewToGraph:true,cleared:true,error:null};
  const marker={id:"new",started:100,deadline:200};
  const evidence=(dir,record=summary,mark=hover,modified=110,now=120)=>reactEvidence("new",dir,record,mark,marker,modified,now);
  assert.equal(evidence("probe-canonical-react-new-123",summary,hover,99),false);
  assert.equal(evidence("probe-canonical-react-new-123",summary,hover,110,201),false);
  assert.equal(evidence("probe-canonical-react-old-123"),false);
  assert.equal(evidence("probe-canonical-react-new-123",{...summary,ok:false},hover),false);
  assert.equal(evidence("probe-canonical-react-new-123",summary,{...hover,cleared:false}),false);
  assert.equal(evidence("probe-canonical-react-new-123",summary,hover),true);
});

test("WGPU required outcomes reject failure, blocked, partial and missing proof", () => {
  const labels=["boot:edit-editor","edit:box-shell-bidirectional-hover","world3d:hover","world3d:selection-click","world3d:wheel-orbit"];
  const examples = ["box-shell-preview", "face-sweep-extrude", "hexagonal-mushroom-column", "sphere-cut-with-torus",
    "sphere-box-fuse", "mesh-workbench", "rectangle-wire-preview", "rectangle-extrude-volume", "box-fillet-preview"];
  const rows = [...labels, "generate:enter", "generate:layout", "generate:add-generation", "viewer:enter", "viewer:layout",
    ...examples.flatMap(example => [`edit:${example}`, `view:${example}`])].map(label => ({ label, verdict: "pass" }));
  assert.equal(wgpuEvidence({booted:true},rows,""),true);
  assert.equal(wgpuEvidence({booted:true},rows.filter(row => row.label !== "view:rectangle-wire-preview"),""),false);
  assert.equal(wgpuEvidence({booted:true},rows.filter(row => row.label !== "generate:add-generation"),""),false);
  assert.equal(wgpuEvidence({booted:true},rows.map(row => row.label === "viewer:enter" ? {...row,verdict:"fallback"} : row),""),false);
  assert.equal(wgpuEvidence({booted:true},[...rows,{label:"world3d:cancel",verdict:"not-observed"}],""),true);
  assert.equal(wgpuEvidence({booted:true},rows.slice(1),""),false);
  assert.equal(wgpuEvidence({booted:true},[...rows,{label:"edit:picker",verdict:"blocked"}],""),false);
  assert.equal(wgpuEvidence({booted:true},rows.map(row=>row.label==="world3d:hover"?{...row,verdict:"partial"}:row),""),false);
  assert.equal(wgpuEvidence({booted:false},rows,""),false);
  assert.equal(wgpuEvidence({booted:true},rows.slice(0,1),"boot"),true);
});

test("run names and deadlines reject ambiguous input", () => {
  assert.throws(()=>runId("../old"));assert.throws(()=>runId(""));assert.equal(runId("new-1"),"new-1");
  assert.throws(()=>deadlineMs("0"));assert.equal(deadlineMs("2"),2000);
});

test("React journey requires every authored example to settle in both roles", () => {
  const examples = ["Column", "Sphere"];
  const labels = ["boot", "generate-mode", "generate-added", "back-to-edit", "viewer-role",
    "edit:No example", "view:No example", "edit:Column", "view:Column", "edit:Sphere", "view:Sphere"];
  const rows = labels.map(label => ({ label, converged: true }));
  assert.equal(reactJourneyEvidence(rows, examples, null), true);
  assert.equal(reactJourneyEvidence(rows.slice(0, -1), examples, null), false);
  assert.equal(reactJourneyEvidence(rows.map(row => row.label === "edit:Sphere" ? { ...row, converged: false } : row), examples, null), false);
  assert.equal(reactJourneyEvidence(rows, examples, "generation controls timed out"), false);
});
