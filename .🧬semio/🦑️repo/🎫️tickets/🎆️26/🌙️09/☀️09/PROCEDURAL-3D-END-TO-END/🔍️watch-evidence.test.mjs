import { test } from "node:test";
import assert from "node:assert/strict";
import fixture from "./🔍️canonical-react-fixture.json" with { type: "json" };
import failureCases from "./🔍️journey-failure-cases.json" with {type:"json"};
import {ORACLES} from "./🐍️example-oracle.mjs";
import { deadlineMs, reactEvidence, reactJourneyEvidence, runId, wgpuEvidence, validateReactLease, validateReactInstall, journeyFailureLines } from "./🔍️watch-evidence.mjs";

test("complete journeys reject browser exceptions and renderer faults",()=>{
 const gpu=["boot:edit-editor","edit:box-shell-bidirectional-hover","world3d:hover","world3d:selection-click","world3d:wheel-orbit","generate:enter","generate:layout","generate:add-generation","viewer:enter","viewer:layout",...Object.keys(ORACLES).flatMap(id=>[`edit:${id}`,`view:${id}`])].map(label=>({label,verdict:"pass"}));
 gpu.push({label:"world3d:cancel",verdict:"not-observed"});
 const react=["boot","generate-mode","generate-added","back-to-edit","viewer-role","edit:No example","view:No example","edit:Column","view:Column"].map(label=>({label,converged:true,draws:[{surfaceId:label.startsWith("view:")?"window:procedural-view-preview":"window:procedural-preview",surfaceRevision:"r",drawRevision:"r",vertices:3}]}));
 for(const row of failureCases.cases){const failures=journeyFailureLines(row.lines);assert.equal(wgpuEvidence({booted:true},gpu,"",failures),row.accepted,row.id);assert.equal(reactJourneyEvidence(react,["Column"],null,failures),row.accepted,row.id);}
 assert.equal(wgpuEvidence({booted:true},gpu,""),false);assert.equal(reactJourneyEvidence(react,["Column"],null),false);
});

test("fresh named React evidence must pass both hover directions and clear", () => {
  const summary={label:"canonical-react-new",ok:true}, hover={graphToPreview:true,previewToGraph:true,cleared:true,error:null};
  const marker={id:"new",started:100,deadline:200,firstComplete:true};
  const evidence=(dir,record=summary,mark=hover,modified=110,now=120)=>reactEvidence("new",dir,record,mark,marker,modified,now);
  assert.equal(reactEvidence("new","probe-canonical-react-new-123",summary,hover,{...marker,firstComplete:false},110,120),false);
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
  assert.equal(wgpuEvidence({booted:true},rows,"",[]),true);
  assert.equal(wgpuEvidence({booted:true},rows.filter(row => row.label !== "view:rectangle-wire-preview"),"",[]),false);
  assert.equal(wgpuEvidence({booted:true},rows.filter(row => row.label !== "generate:add-generation"),"",[]),false);
  assert.equal(wgpuEvidence({booted:true},rows.map(row => row.label === "viewer:enter" ? {...row,verdict:"fallback"} : row),"",[]),false);
  assert.equal(wgpuEvidence({booted:true},[...rows,{label:"world3d:cancel",verdict:"not-observed"}],"",[]),true);
  assert.equal(wgpuEvidence({booted:true},rows.slice(1),"",[]),false);
  assert.equal(wgpuEvidence({booted:true},[...rows,{label:"edit:picker",verdict:"blocked"}],"",[]),false);
  assert.equal(wgpuEvidence({booted:true},rows.map(row=>row.label==="world3d:hover"?{...row,verdict:"partial"}:row),"",[]),false);
  assert.equal(wgpuEvidence({booted:false},rows,"",[]),false);
  assert.equal(wgpuEvidence({booted:true},rows.slice(0,1),"boot",[]),true);
});

test("run names and deadlines reject ambiguous input", () => {
  assert.throws(()=>runId("../old"));assert.throws(()=>runId(""));assert.equal(runId("new-1"),"new-1");
  assert.throws(()=>deadlineMs("0"));assert.equal(deadlineMs("2"),2000);
});

test("React journey requires every authored example to settle in both roles", () => {
  const examples = ["Column", "Sphere"];
  const labels = ["boot", "generate-mode", "generate-added", "back-to-edit", "viewer-role",
    "edit:No example", "view:No example", "edit:Column", "view:Column", "edit:Sphere", "view:Sphere"];
  const rows = labels.map(label => ({ label, converged: true, draws: [{ surfaceId: label.startsWith("view:") ? "window:procedural-view-preview" : "window:procedural-preview", surfaceRevision: "r", drawRevision: "r", vertices: 3 }] }));
  assert.equal(reactJourneyEvidence(rows, examples, null, []), true);
  assert.equal(reactJourneyEvidence(rows.slice(0, -1), examples, null, []), false);
  assert.equal(reactJourneyEvidence(rows.map(row => row.label === "view:Sphere" ? { ...row, draws: [{ ...row.draws[0], drawRevision: "old" }] } : row), examples, null, []), false);
  assert.equal(reactJourneyEvidence(rows.map(row => row.label === "edit:Column" ? { ...row, draws: [] } : row), examples, null, []), false);
  assert.equal(reactJourneyEvidence(rows.map(row => row.label === "edit:Sphere" ? { ...row, converged: false } : row), examples, null, []), false);
  assert.equal(reactJourneyEvidence(rows, examples, "generation controls timed out", []), false);
});


test("React serve proof binds fresh exact owner, instance and live lease", () => {
  const lease = fixture.lease;
  const value = {owner:lease.owner,root:fixture.root,notBefore:fixture.notBefore,logModified:fixture.logModified,alive:true,lease,log:fixture.log};
  assert.equal(validateReactLease(value).origin, lease.origin);
  assert.throws(()=>validateReactLease({...value,alive:false}));
  assert.throws(()=>validateReactLease({...value,notBefore:121}));
  assert.throws(()=>validateReactLease({...value,logModified:99}));
  assert.throws(()=>validateReactLease({...value,root:"/products/c/other/instances/abc/generation3d"}));
  assert.throws(()=>validateReactLease({...value,owner:"owner-2"}));
  assert.throws(()=>validateReactLease({...value,lease:{...lease,state:"starting"}}));
  assert.throws(()=>validateReactLease({...value,lease:{...lease,pid:43},previous:lease}));
  assert.throws(()=>validateReactLease({...value,log:value.log.replace("38214","38215")}));
});


test("private activation and shared extension installation retain distinct digest authorities", () => {
  const shared={pluginId:"flow-extension-brep",artifactSha256:"shared-hash",rebuiltAt:"shared-time"};
  const install={extensionId:"flow-extension-brep",moduleUrl:"/ext/🌉️bridge.js",packageHash:"shared-hash",installedAt:"shared-time"};
  assert.doesNotThrow(()=>validateReactInstall(install,shared,"flow-extension-brep","/ext/"));
  assert.throws(()=>validateReactInstall(install,{...shared,artifactSha256:"private-package-hash"},"flow-extension-brep","/ext/"));
  assert.throws(()=>validateReactInstall({...install,moduleUrl:"/other/🌉️bridge.js"},shared,"flow-extension-brep","/ext/"));
  assert.throws(()=>validateReactInstall(install,undefined,"flow-extension-brep","/ext/"));
});
