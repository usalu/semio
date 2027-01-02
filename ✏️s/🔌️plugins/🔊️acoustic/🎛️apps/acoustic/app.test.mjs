import test from "node:test";
import assert from "node:assert/strict";
import {csvParse} from "d3-dsv";
import {simulate} from "./engine.mjs";
import { exportAnalysis } from "./analysis-export.mjs";

test("renders a localized workspace and applies a room edit", async () => {
  const handlers = {};
  const root = { innerHTML: "", querySelector: () => null, querySelectorAll: () => [] };
  const saved = new Map([["semio-acoustic-language", "constructor"]]);
  Object.defineProperty(globalThis, "navigator", { value: { languages: ["en-US"], locks: { request: async (_name, operation) => operation() } }, configurable: true });
  globalThis.localStorage = { getItem: (key) => saved.get(key) ?? null, setItem: (key, value) => saved.set(key, value) };
  const viewSaved = new Map();
  globalThis.sessionStorage = { getItem: (key) => viewSaved.get(key) ?? null, setItem: (key, value) => viewSaved.set(key, value) };
  let coverageRequest, analysisJob;
  globalThis.Worker = class {
    constructor(url) { this.analysis = url.pathname.endsWith("/analysis-export.worker.js"); }
    postMessage(data) {
      if (!this.analysis) { coverageRequest = data; return; }
      const onProgress = (done, total) => {
        if (!this.terminated) this.onmessage({ data: { type: "progress", id: data.id, done, total } });
      };
      analysisJob = exportAnalysis(data.scene, { format: data.format, onProgress }).then(text => {
        if (!this.terminated) this.onmessage({ data: { type: "done", id: data.id, text } });
      });
    }
    terminate() { this.terminated = true; }
  };
  let focusedProfile = false;
  let exported;
  globalThis.URL.createObjectURL = (blob) => {
    exported = blob;
    return "blob:test";
  };
  globalThis.URL.revokeObjectURL = () => {};
  globalThis.document = {
    documentElement: {},
    createElement: () => ({ click() {} }),
    querySelector: (selector) =>
      selector === "#app"
        ? root
        : ['[data-file="room-geometry"]', '[data-file="project"]'].includes(selector)
          ? { click() {} }
        : selector === '[data-path="boundary.2"]'
          ? {
              focus: () => {
                focusedProfile = true;
              },
            }
          : null,
    querySelectorAll: () => [],
    addEventListener: (name, handler) => {
      const previous = handlers[name];
      handlers[name] = previous
        ? async (event) => {
            await previous(event);
            await handler(event);
          }
        : handler;
    },
  };
  await import("./app.mjs");
  const {createProject,encodeProject}=await import('./project.mjs');
  const currentProject=createProject(), oldProject=structuredClone(currentProject);oldProject.scene.room.width=15;
  const eventFor=file=>({target:{matches:()=>false,dataset:{file:'project'},files:[file]}});
  const roomBytes=project=>new TextEncoder().encode(JSON.stringify(encodeProject(project))).buffer;
  let resolveOld;
  const oldFile={size:1,arrayBuffer:()=>new Promise(resolve=>{resolveOld=resolve})};
  const newestFile={size:1,arrayBuffer:async()=>roomBytes(currentProject)};
  const oldRead=handlers.change(eventFor(oldFile));
  await handlers.change(eventFor(newestFile));
  resolveOld(roomBytes(oldProject));
  await oldRead;
  assert.match(root.innerHTML,/240\.0/);
  let rejectOld;
  const failedFile={size:1,arrayBuffer:()=>new Promise((resolve,reject)=>{rejectOld=reject})};
  const failingRead=handlers.change(eventFor(failedFile));
  await handlers.change(eventFor(newestFile));
  rejectOld(new Error('late failure'));
  await failingRead;
  assert.doesNotMatch(root.innerHTML,/Could not import this project/);
  const openProject = () => handlers.click({ target: { closest: selector => selector === "[data-action]" ? { dataset: { action: "import-project" } } : null } });
  const setRoomWidth = value => handlers.change({ target: { matches: () => false, dataset: { path: "room.width" }, value, checkValidity: () => true } });
  const importedFile = { size: 1, arrayBuffer: async () => roomBytes(oldProject) };
  await openProject();
  await setRoomWidth("11");
  await handlers.change(eventFor(importedFile));
  assert.match(root.innerHTML, /264\.0/);
  assert.match(root.innerHTML, /The room changed while opening this file/);
  await openProject();
  const projectBytes = Promise.withResolvers();
  const delayedImport = handlers.change(eventFor({ size: 1, arrayBuffer: () => projectBytes.promise }));
  await setRoomWidth("12");
  projectBytes.resolve(roomBytes(oldProject));
  await delayedImport;
  assert.match(root.innerHTML, /288\.0/);
  await openProject();
  await handlers.change(eventFor(importedFile));
  assert.match(root.innerHTML, /360\.0/);
  await openProject();
  await handlers.change(eventFor(newestFile));
  assert.match(root.innerHTML, /Hear the space before it exists/);
  assert.match(root.innerHTML, /240\.0/);
  assert.match(root.innerHTML, /Clarity C50/);
  assert.match(root.innerHTML, /Absorption profile/);
  assert.match(root.innerHTML, /optgroup label="Hard surfaces"/);
  assert.match(root.innerHTML, /class="profile-bands" role="group" aria-label="Absorption profile"/);
  await handlers.click({ target: { closest: (selector) => (selector === "[data-action]" ? { dataset: { action: "profile-band", band: "2" } } : null) } });
  assert.equal(focusedProfile, true);
  assert.match(root.innerHTML, /Sound arrivals/);
  assert.match(root.innerHTML, /Download arrival paths CSV/);
  await handlers.click({target:{closest:selector=>selector==='[data-action]'?{dataset:{action:'arrival-export'}}:null}});
  assert.match(await exported.text(), /ordered surfaces/);
  assert.match(root.innerHTML, /Energy decay over time/);
  assert.match(root.innerHTML, /Room coverage/);
  assert.match(root.innerHTML, /data-room-modes/);
  assert.match(root.innerHTML, /Predicted frequencies for a rectangular room/);
  assert.match(root.innerHTML, /Higher-order specular analysis/);
  assert.match(root.innerHTML, /data-specular-order type="number" min="2" max="40" step="1" value="24"/);
  assert.match(root.innerHTML, /Room A\/B comparison/);
  await handlers.click({ target: { closest: (selector) => (selector === "[data-action]" ? { dataset: { action: "reference-capture" } } : null) } });
  assert.equal(JSON.parse(saved.get("semio-acoustic-reference")).room.width, 10);
  await handlers.click({ target: { closest: (selector) => (selector === "[data-action]" ? { dataset: { action: "audition-reference" } } : null) } });
  assert.match(root.innerHTML, /data-action="audition-reference" aria-pressed="true"/);
  assert.match(root.innerHTML, /Listening height/);
  assert.match(root.innerHTML, /Grid resolution/);
  assert.match(root.innerHTML, /reflections up to second order/);
  await handlers.change({ target: { matches: () => false, dataset: { select: "coverageResolution" }, value: "20" } });
  await handlers.change({ target: { matches: () => false, dataset: { select: "coverageMetric" }, value: "clarity50" } });
  await handlers.change({ target: { matches: (selector) => selector === "[data-coverage-height]", dataset: {}, value: "0.8" } });
  let prefs = JSON.parse(viewSaved.get("semio-acoustic-room-view")).coverage;
  assert.deepEqual(prefs, { height: 0.8, resolution: 20, metric: "clarity50" });
  await handlers.click({ target: { closest: (selector) => (selector === "[data-action]" ? { dataset: { action: "coverage-receiver" } } : null) } });
  prefs = JSON.parse(viewSaved.get("semio-acoustic-room-view")).coverage;
  assert.equal(prefs.height, 1.5);
  await handlers.click({ target: { closest: (selector) => (selector === "[data-action]" ? { dataset: { action: "coverage-run" } } : null) } });
  assert.deepEqual(coverageRequest.grid, { height: 1.5, columns: 20, rows: 20 });
  await handlers.click({ target: { closest: (selector) => (selector === "[data-action]" ? { dataset: { action: "coverage-cancel" } } : null) } });
  assert.match(root.innerHTML, /All sources at this listener/);
  await handlers.change({ target: { matches: () => false, dataset: { select: "audioScope" }, value: "all" } });
  assert.match(root.innerHTML, /value="all" selected/);
  assert.match(root.innerHTML, /EDT/);
  await handlers.change({ target: { matches: () => false, dataset: { select: "decayBand" }, value: "2" } });
  assert.match(root.innerHTML, /value="2" selected/);
  assert.match(root.innerHTML, /Inspect a sound path/);
  await handlers.change({ target: { matches: () => false, dataset: { select: "path" }, value: "direct" } });
  assert.match(root.innerHTML, /Relative energy:/);
  assert.match(root.innerHTML, /stroke-width="4"/);
  await handlers.click({ target: { closest: (selector) => (selector === "[data-action]" ? { dataset: { action: "csv" } } : null) } });
  await analysisJob;
  assert.match(await exported.text(), /direct arrival \(ms\)/);
  const expectedPair=simulate(currentProject.scene).pairs[0];
  const analytics=csvParse(await exported.text());
  assert.equal(Number(analytics[0]["Ts (ms)"]),expectedPair.centreTime*1000);
  assert.equal(Number(analytics[1]["Ts (ms)"]),expectedPair.metricsByBand[0].centreTime*1000);
  const expectedBands=simulate(currentProject.scene).bands;
  assert.equal(analytics[0]["Sabine RT60 (s)"],"");
  assert.equal(analytics[0]["Eyring RT60 (s)"],"");
  assert.equal(Number(analytics[1]["Sabine RT60 (s)"]),expectedBands[0].rt60);
  assert.equal(Number(analytics[1]["Eyring RT60 (s)"]),expectedBands[0].eyringRt60);
  assert.match(root.innerHTML,/Sabine RT60 \(s\)/);
  assert.match(root.innerHTML,/Eyring RT60 \(s\)/);
  await handlers.click({ target: { closest: (selector) => (selector === "[data-action]" ? { dataset: { action: "analysis-json" } } : null) } });
  await analysisJob;
  assert.equal(exported.type, "application/json");
  assert.deepEqual(JSON.parse(await exported.text()), JSON.parse(JSON.stringify(simulate(currentProject.scene))));

  const tsLabel=new Intl.NumberFormat("en",{minimumFractionDigits:1,maximumFractionDigits:1}).format(expectedPair.centreTime*1000);
  assert.ok(root.innerHTML.includes("Centre time Ts: "+tsLabel+" ms"));
  assert.match(root.innerHTML,/Centre time Ts \(ms\)/);

  const { encodeRoomObj } = await import("./room-obj.mjs");
  const pendingObj = Promise.withResolvers();
  const geometryFileEvent = file => ({ target: { matches: () => false, dataset: { file: "room-geometry" }, files: [file] } });
  const openGeometry = () => handlers.click({ target: { closest: selector => selector === "[data-action]" ? { dataset: { action: "geometry-import" } } : null } });
  const chooseImportMode = value => handlers.change({ target: { matches: selector => selector === "[data-geometry-import-mode]", dataset: {}, value } });
  const exportProject = async () => { await handlers.click({ target: { closest: selector => selector === "[data-action]" ? { dataset: { action: "export" } } : null } }); return JSON.parse(await exported.text()).project; };
  const beforeFit = await exportProject();
  await chooseImportMode("fit");
  await openGeometry();
  await chooseImportMode("replace");
  await handlers.change(geometryFileEvent({ name: "fit.obj", size: 1024, arrayBuffer: async () => new TextEncoder().encode(encodeRoomObj(oldProject.scene)).buffer }));
  const fitted = await exportProject();
  assert.equal(fitted.scene.room.width, oldProject.scene.room.width);
  assert.deepEqual({ ...fitted.scene.room, width: beforeFit.scene.room.width }, beforeFit.scene.room);
  assert.equal(fitted.scene.sources[0].position.x, beforeFit.scene.sources[0].position.x / beforeFit.scene.room.width * oldProject.scene.room.width);
  assert.deepEqual({ ...fitted.scene.sources[0], position: beforeFit.scene.sources[0].position }, beforeFit.scene.sources[0]);
  assert.deepEqual({ ...fitted, scene: beforeFit.scene }, beforeFit);
  await handlers.click({ target: { closest: selector => selector === "[data-action]" ? { dataset: { action: "undo" } } : null } });
  assert.deepEqual(await exportProject(), beforeFit);
  await chooseImportMode("fit");
  await openGeometry();
  const pendingFit = Promise.withResolvers();
  const staleFit = handlers.change(geometryFileEvent({ name: "stale-fit.obj", size: 1024, arrayBuffer: () => pendingFit.promise }));
  await handlers.change({ target: { matches: () => false, dataset: { path: "room.width" }, value: "11", checkValidity: () => true } });
  pendingFit.resolve(new TextEncoder().encode(encodeRoomObj(oldProject.scene)).buffer);
  await staleFit;
  assert.equal((await exportProject()).scene.room.width, 11);
  await handlers.click({ target: { closest: selector => selector === "[data-action]" ? { dataset: { action: "undo" } } : null } });
  await openGeometry();
  const cancelledFitRead = Promise.withResolvers();
  const cancelledFit = handlers.change(geometryFileEvent({ name: "cancelled-fit.obj", size: 1024, arrayBuffer: () => cancelledFitRead.promise }));
  handlers.cancel({ target: { dataset: { file: "room-geometry" } } });
  cancelledFitRead.resolve(new TextEncoder().encode(encodeRoomObj(oldProject.scene)).buffer);
  await cancelledFit;
  assert.deepEqual(await exportProject(), beforeFit);
  await chooseImportMode("replace");
  await openGeometry();
  await handlers.change({ target: { matches: () => false, dataset: { path: "room.width" }, value: "11", checkValidity: () => true } });
  await handlers.change(geometryFileEvent({ name: "stale.obj", size: 1024, arrayBuffer: async () => new TextEncoder().encode(encodeRoomObj(oldProject.scene)).buffer }));
  assert.match(root.innerHTML, /264\.0/);
  assert.match(root.innerHTML, /Another tab saved a room change/);
  await handlers.click({ target: { closest: selector => selector === "[data-action]" ? { dataset: { action: "undo" } } : null } });
  const chooseUnit = value => handlers.change({ target: { matches: selector => selector === "[data-geometry-units]", dataset: {}, value } });
  await chooseUnit("cm");
  await openGeometry();
  await chooseUnit("m");
  await handlers.change(geometryFileEvent({ name: "room.obj", size: 1024, arrayBuffer: async () => new TextEncoder().encode(encodeRoomObj(oldProject.scene, "cm")).buffer }));
  assert.match(root.innerHTML, /360\.0/);
  await handlers.click({ target: { closest: selector => selector === "[data-action]" ? { dataset: { action: "undo" } } : null } });
  await chooseUnit("auto");
  await openGeometry();
  const geometryRead = handlers.change(geometryFileEvent({
    name: "delayed.obj", size: 1024, arrayBuffer: () => pendingObj.promise,
  }));
  await handlers.change({ target: { matches: () => false, dataset: { path: "room.width" }, value: "12", checkValidity: () => true } });
  assert.match(root.innerHTML, /288\.0/);
  pendingObj.resolve(new TextEncoder().encode(encodeRoomObj(oldProject.scene)).buffer);
  await geometryRead;
  assert.match(root.innerHTML, /288\.0/);
  let readOversized = false;
  await openGeometry();
  await handlers.change(geometryFileEvent({
    name: "oversized.obj", size: 65537, arrayBuffer: async () => { readOversized = true; },
  }));
  assert.equal(readOversized, false);
  assert.match(root.innerHTML, /closed rectangular shell/);
  await handlers.click({ target: { closest: (selector) => (selector === "[data-action]" ? { dataset: { action: "undo" } } : null) } });
  assert.match(root.innerHTML, /240\.0/);
  await handlers.click({ target: { closest: (selector) => (selector === "[data-action]" ? { dataset: { action: "redo" } } : null) } });
  assert.match(root.innerHTML, /288\.0/);
  await handlers.change({ target: { matches: () => false, dataset: { path: "boundary.2" }, value: "0.42", checkValidity: () => true } });
  assert.match(root.innerHTML, /500 Hz: 0.42/);
  await handlers.click({ target: { closest: (selector) => (selector === "[data-action]" ? { dataset: { action: "profile-undo" } } : null) } });
  assert.match(root.innerHTML, /500 Hz: 0.20/);
  await handlers.change({ target: { matches: () => false, dataset: { preset: "room" }, value: "studioPreset" } });
  assert.match(root.innerHTML, /54\.0/);
  await handlers.change({target:{matches:()=>false,dataset:{path:'receiver.heading'},value:'45',checkValidity:()=>true}});
  await handlers.click({target:{closest:selector=>selector==='[data-action]'?{dataset:{action:'add-receiver'}}:null}});
  assert.match(root.innerHTML,/data-path="receiver.heading" value="0"/);
  await handlers.change({target:{matches:()=>false,dataset:{select:'receiver'},value:'0'}});
  assert.match(root.innerHTML,/data-path="receiver.heading" value="45"/);
  await handlers.click({target:{closest:selector=>selector==='[data-action]'?{dataset:{action:'export'}}:null}});
  const headingExport=JSON.parse(await exported.text());
  assert.deepEqual(headingExport.project.scene.receivers.map(r=>r.heading),[45,0]);
  assert.equal(Object.hasOwn(headingExport.project,'heading'),false);
  const unsafe=structuredClone(currentProject);
  unsafe.scene.sources=['=SUM(1,2)','+cmd','-source','@name','ordinary'].map(id=>({...structuredClone(unsafe.scene.sources[0]),id}));
  unsafe.scene.receivers=[{...structuredClone(unsafe.scene.receivers[0]),id:'  =listener',position:{x:9,y:4,z:1.5}},{...structuredClone(unsafe.scene.receivers[0]),id:'listener'}];
  Object.values(unsafe.scene.room.boundaries).forEach(b=>b.fill(.01));
  await openGeometry();
  handlers.cancel({ target: { dataset: { file: "room-geometry" } } });
  const pendingProject = Promise.withResolvers();
  const projectRead = handlers.change(eventFor({ size: 1, arrayBuffer: () => pendingProject.promise }));
  let readCancelledGeometry = false;
  await handlers.change(geometryFileEvent({
    name: "cancelled.obj", size: 1, arrayBuffer: async () => { readCancelledGeometry = true; },
  }));
  assert.equal(readCancelledGeometry, false);
  pendingProject.resolve(roomBytes(unsafe));
  await projectRead;
  await handlers.click({target:{closest:selector=>selector==='[data-action]'?{dataset:{action:'view-3d'}}:null}});
  assert.match(root.innerHTML, /aria-label="Source 2" aria-pressed="false" data-preview-point="source:1"/);
  const persistedBeforeSelection = JSON.stringify([...saved]);
  let markerFocus = 0;
  const marker = value => ({ dataset: { previewPoint: value }, focus: () => markerFocus++, matches: selector => selector === '[data-preview-point]', closest: selector => selector === '[data-preview-point]' ? markerTarget : null });
  let markerTarget = marker('source:1');
  await handlers.click({target: markerTarget});
  assert.equal(JSON.parse(viewSaved.get('semio-acoustic-room-view')).source, 1);
  assert.match(root.innerHTML, /aria-label="Source 2" aria-pressed="true"/);
  markerTarget = marker('receiver:1');
  await handlers.keydown({target: markerTarget, key:'Enter', preventDefault() {}});
  assert.equal(JSON.parse(viewSaved.get('semio-acoustic-room-view')).receiver, 1);
  assert.match(root.innerHTML, /aria-label="Listener 2" aria-pressed="true"/);
  assert.equal(markerFocus, 2);
  assert.equal(JSON.stringify([...saved]), persistedBeforeSelection);
  await handlers.click({target:{closest:selector=>selector==='[data-action]'?{dataset:{action:'csv'}}:null}});
  await analysisJob;
  const safeRows=csvParse(await exported.text());
  for(const id of ['=SUM(1,2)','+cmd','-source','@name'])assert.ok(safeRows.some(row=>row.source==="'" + id));
  assert.ok(safeRows.some(row=>row.source==='ordinary'));
  assert.ok(safeRows.some(row=>row.listener==="'  =listener"));
  assert.ok(safeRows.some(row=>row.listener==='listener'));
  assert.equal(safeRows.filter(row=>row.source==="'=SUM(1,2)"&&row.listener==='listener').length,7);
  const actual=safeRows.find(row=>row.source==='ordinary'&&row.listener==='listener'&&row['frequency (Hz)']==='broadband');
  const expected=simulate(unsafe.scene).pairs.find(pair=>pair.sourceId==='ordinary'&&pair.receiverId==='listener');
  assert.ok(expected.clarity50<0);
  assert.equal(actual['C50 (dB)'],String(expected.clarity50));
  const fullyAbsorbing=structuredClone(currentProject);
  Object.values(fullyAbsorbing.scene.room.boundaries).forEach(b=>b.fill(1));
  await handlers.change(eventFor({size:1,arrayBuffer:async()=>roomBytes(fullyAbsorbing)}));
  await handlers.click({target:{closest:selector=>selector==='[data-action]'?{dataset:{action:'csv'}}:null}});
  await analysisJob;
  const absorptionRows=csvParse(await exported.text());
  assert.equal(absorptionRows[1]["Eyring RT60 (s)"],"0");
  assert.ok(Number(absorptionRows[1]["Sabine RT60 (s)"])>0);
  const { encodeListeningHandoff } = await import("./listening-handoff.mjs");
  const handoff = new TextEncoder().encode(JSON.stringify(encodeListeningHandoff(currentProject, { name: "voice.wav", size: 4096 })));
  await handlers.change(eventFor({ size: handoff.length, arrayBuffer: async () => handoff.buffer }));
  assert.match(root.innerHTML, /Select the saved audio file to resume this audition/);
  assert.match(root.innerHTML, /voice\.wav/);
  assert.match(root.innerHTML, /data-action="play" disabled/);
  await handlers.change({ target: { matches: () => false, dataset: { file: "audio" }, files: [{ name: "other.wav", size: 4096 }] } });
  assert.match(root.innerHTML, /does not match the saved name and size/);
  const node = () => ({ gain: { value: 0, setValueAtTime() {} }, frequency: { value: 0 }, Q: { value: 0 }, threshold: { value: 0 }, knee: { value: 0 }, ratio: { value: 0 }, attack: { value: 0 }, release: { value: 0 }, connect(next) { return next; } });
  globalThis.AudioContext = class {
    createGain() { return node(); }
    createBiquadFilter() { return node(); }
    createDynamicsCompressor() { return node(); }
    async decodeAudioData() { return { duration: 2 }; }
  };
  await handlers.change({ target: { matches: () => false, dataset: { file: "audio" }, files: [{ name: "voice.wav", size: 4096, arrayBuffer: async () => new ArrayBuffer(8) }] } });
  assert.doesNotMatch(root.innerHTML, /Select the saved audio file/);
  assert.match(root.innerHTML, /Save listening handoff/);
  await handlers.click({ target: { closest: selector => selector === "[data-action]" ? { dataset: { action: "export-listening" } } : null } });
  assert.deepEqual(JSON.parse(await exported.text()).audio, { name: "voice.wav", size: 4096 });
  await handlers.change(eventFor({ size: handoff.length, arrayBuffer: async () => handoff.buffer }));
  await handlers.click({ target: { closest: selector => selector === "[data-action]" ? { dataset: { action: "clear-audio" } } : null } });
  assert.doesNotMatch(root.innerHTML, /data-action="play" disabled/);
  assert.doesNotMatch(root.innerHTML, /Select the saved audio file/);
  await handlers.change({ target: { matches: (selector) => selector === "[data-language-select]", value: "de" } });
  assert.match(root.innerHTML, /Den Raum hören/);
  assert.match(root.innerHTML, /Schwerpunktzeit Ts/);
  assert.match(root.innerHTML, /class="profile-bands" role="group" aria-label="Absorptionsprofil"/);
});

test("3D preview projects room geometry and ordered reflections", async () => {
  const { preview3d } = await import("./preview3d.mjs");
  const { createDefaultScene, simulate } = await import("./engine.mjs");
  const scene = createDefaultScene(),
    pair = simulate(scene).pairs[0];
  const image = preview3d(scene, pair);
  assert.match(image, /data-orbit="view"/);
  assert.match(image, /stroke-dasharray="5 5"/);
  assert.match(image, /role="button"[^>]*aria-label="Source 1"[^>]*aria-pressed="true"/);
  assert.notEqual(image, preview3d(scene, pair, { yaw: 1, zoom: 1.4 }));
  const turned=structuredClone(scene);turned.receivers[0].heading=90;
  assert.notEqual(image,preview3d(turned,pair));
});
