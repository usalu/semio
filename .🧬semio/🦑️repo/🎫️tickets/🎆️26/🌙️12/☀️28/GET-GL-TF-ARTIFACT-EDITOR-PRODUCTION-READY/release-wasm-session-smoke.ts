import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [editorPackage, graphPackage] = process.argv.slice(2);
assert.ok(editorPackage && graphPackage, "Pass the published editor and Graph package directories");

async function openPackage(packageDirectory: string, stem: string) {
  const wasm = await readFile(join(packageDirectory, stem + "_bg.wasm"));
  const binding = await import(pathToFileURL(resolve(packageDirectory, stem + ".js")).href);
  assert.ok(WebAssembly.validate(wasm));
  await binding.default({ module_or_path: wasm });
  return binding;
}

const editor = await openPackage(editorPackage, "framework_editor");
const session = new editor.EditorSession();
try {
  session.setText("node Straße 🧊\n");
  session.setSelectionRange(0, 4);
  assert.equal(session.selectionText(), "node");
  session.replaceSelection("mesh");
  assert.equal(session.text(), "mesh Straße 🧊\n");
  session.insertText("!");
  assert.equal(session.text(), "mesh! Straße 🧊\n");
} finally {
  session.free();
}

const graph = await openPackage(graphPackage, "framework_os_node_graph");
const graphSession = new graph.GraphSession();
const dagSession = new graph.DagSession();
try {
  graphSession.setSize(640, 480, 1);
  const target = [123, 245];
  const world = graphSession.worldFromScreen(...target);
  assert.equal(world.length, 2);
  assert.ok(world.every(Number.isFinite));
  const graphSnapshot = JSON.parse(graphSession.hostSnapshotJson());
  assert.ok(graphSnapshot && typeof graphSnapshot === "object");
  assert.deepEqual(graphSession.selectedNodeIds(), []);
  const dagSnapshot = dagSession.hostSnapshotJson();
  dagSession.loadHostSnapshotJson(dagSnapshot);
  assert.deepEqual(JSON.parse(dagSession.hostSnapshotJson()), JSON.parse(dagSnapshot));
} finally {
  graphSession.free();
  dagSession.free();
}

console.log("Published WebAssembly editor and Graph bindings instantiated and passed CPU session checks.");

if (process.argv.includes("--browser")) {
  const { existsSync } = await import("node:fs");
  const { chromium } = await import("playwright");
  const packagePaths = new Map([
    ["/editor/framework_editor.js", join(editorPackage, "framework_editor.js")],
    ["/editor/framework_editor_bg.wasm", join(editorPackage, "framework_editor_bg.wasm")],
    ["/graph/framework_os_node_graph.js", join(graphPackage, "framework_os_node_graph.js")],
    ["/graph/framework_os_node_graph_bg.wasm", join(graphPackage, "framework_os_node_graph_bg.wasm")],
  ]);
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch(request) {
      const path = new URL(request.url).pathname;
      if (path === "/") {
        return new Response("<!doctype html><title>Release WebAssembly package check</title>", {
          headers: { "Content-Type": "text/html; charset=utf-8" },
        });
      }
      const file = packagePaths.get(path);
      if (!file) return new Response(null, { status: 404 });
      return new Response(Bun.file(file), {
        headers: { "Content-Type": file.endsWith(".wasm") ? "application/wasm" : "text/javascript" },
      });
    },
  });
  try {
    const browser = await chromium.launch({
      headless: true,
      channel: existsSync(chromium.executablePath()) ? undefined : "chrome",
    });
    try {
      const page = await browser.newPage();
      const responses = new Map<string, number>();
      page.on("response", (response) => responses.set(new URL(response.url()).pathname, response.status()));
      await page.goto(server.url.href);
      const result = await page.evaluate(async () => {
        const editorPath = "/editor/framework_editor.js";
        const graphPath = "/graph/framework_os_node_graph.js";
        const editorBindings = await import(editorPath);
        const graphBindings = await import(graphPath);
        await Promise.all([editorBindings.default(), graphBindings.default()]);
        const editorSession = new editorBindings.EditorSession();
        const graphSession = new graphBindings.GraphSession();
        try {
          editorSession.setText("Straße 🧊");
          return [editorSession.text(), graphSession.selectedNodeIds()];
        } finally {
          editorSession.free();
          graphSession.free();
        }
      });
      assert.deepEqual(result, ["Straße 🧊", []]);
      for (const path of packagePaths.keys()) assert.equal(responses.get(path), 200, path);
      console.log("Chromium loaded both published binding and WebAssembly pairs over HTTP.");
    } finally {
      await browser.close();
    }
  } finally {
    await server.stop(true);
  }
}
