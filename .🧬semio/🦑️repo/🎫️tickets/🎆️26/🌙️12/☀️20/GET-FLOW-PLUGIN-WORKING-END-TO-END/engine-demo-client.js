import flowInit, { DagSession } from "/flow/flow_core.js";
import graphInit, { GraphSession } from "/graph/framework_os_node_graph.js";
import editorInit, { EditorSession } from "/editor/framework_editor.js";
const translations = { en: { title: "Flow engine demonstration", scope: "This local demonstration runs the packaged engines. It is not the Flow application or official release.", flow: "Flow camera and snapshot", camera: "Apply camera", roundtrip: "Round-trip snapshot", graph: "Graph selection", select: "Select fixture nodes", clear: "Clear selection", text: "Text", setText: "Set text", replacement: "Replacement", replace: "Replace selection", ready: "Ready", loading: "Loading engines…", failed: "Failed" }, de: { title: "Flow-Engine-Demonstration", scope: "Diese lokale Demonstration verwendet die paketierten Engines. Sie ist weder die Flow-Anwendung noch eine offizielle Veröffentlichung.", flow: "Flow-Kamera und Momentaufnahme", camera: "Kamera anwenden", roundtrip: "Momentaufnahme wiederherstellen", graph: "Graphauswahl", select: "Beispielknoten auswählen", clear: "Auswahl aufheben", text: "Text", setText: "Text setzen", replacement: "Ersetzung", replace: "Auswahl ersetzen", ready: "Bereit", loading: "Engines werden geladen…", failed: "Fehlgeschlagen" } };
let language = "", state = "loading";
function translate() { const t = translations[language]; document.getElementById("app").hidden = !t; document.getElementById("choose").hidden = !!t; if (!t)
    return; document.documentElement.lang = language; document.title = t.title; for (const el of document.querySelectorAll("[data-i18n]"))
    el.textContent = t[el.dataset.i18n]; document.getElementById("status").textContent = state === "ready" ? t.ready : state === "loading" ? t.loading : t.failed + ": " + state; }
const choice = document.getElementById("language");
choice.onchange = () => { language = choice.value; translate(); };
const requested = new URL(location.href).searchParams.get("lang"), preferred = requested === null ? navigator.languages.map(x => x.toLowerCase().split("-")[0]).find(x => x === "en" || x === "de") : requested;
if (preferred === "en" || preferred === "de") {
    language = preferred;
    choice.value = preferred;
}
translate();
const $ = id => document.getElementById(id), show = (id, value) => $(id).textContent = JSON.stringify(value, null, 2);
try {
    const fixture = await fetch("/fixture.json").then(r => r.json());
    await Promise.all([flowInit(), graphInit(), editorInit()]);
    const dag = new DagSession();
    dag.setSize(400, 300, 1);
    const graph = new GraphSession();
    graph.setSize(400, 300, 1);
    graph.syncFromSceneJson(JSON.stringify(fixture.scene));
    const editor = new EditorSession();
    editor.setText(fixture.initialText);
    const flowView = () => show("flow-output", { snapshot: JSON.parse(dag.hostSnapshotJson()), worldOrigin: [...dag.screenToWorld(200, 150)], worldAt: [...dag.screenToWorld(240, 190)] });
    const graphView = () => show("graph-output", { snapshot: JSON.parse(graph.hostSnapshotJson()), selected: graph.selectedNodeIds() });
    const editorView = () => show("editor-output", { text: editor.text(), selection: editor.selectionText() });
    $("camera").onclick = () => { dag.setCamera(Number($("x").value), Number($("y").value), Number($("zoom").value)); flowView(); };
    $("roundtrip").onclick = () => { const snapshot = dag.hostSnapshotJson(); dag.loadHostSnapshotJson(snapshot); flowView(); };
    $("select").onclick = () => { graph.selectAll(); graphView(); };
    $("clear").onclick = () => { graph.syncInteraction("[]"); graphView(); };
    $("set-text").onclick = () => { editor.setText($("text").value); editorView(); };
    $("replace-all").onclick = () => { editor.selectAll(); editor.replaceSelection($("replace").value); editorView(); };
    flowView();
    graphView();
    editorView();
    state = "ready";
    translate();
}
catch (error) {
    state = String(error);
    translate();
    throw error;
}
