const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const ts = require("typescript");

function actualModule(file, imports) {
  const { outputText, diagnostics } = ts.transpileModule(fs.readFileSync(file, "utf8"), {
    fileName: file,
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, jsx: ts.JsxEmit.ReactJSX },
    reportDiagnostics: true,
  });
  assert.deepEqual(diagnostics, []);
  const module = { exports: {} };
  new Function("require", "module", "exports", outputText)(
    name => {
      const match = Object.keys(imports).find(key => name.includes(key));
      assert.ok(match, name);
      return imports[match];
    },
    module,
    module.exports,
  );
  return module.exports;
}

async function main() {
  const [hostFile, fixtureFile] = process.argv.slice(2);
  const fixture = JSON.parse(fs.readFileSync(fixtureFile, "utf8"));
  const work = fixture.catalogue;
  const camera = actualModule(path.join(path.dirname(hostFile), "../📷️camera-math/🟦️.ts"), {
    "@semio-tech/framework": {},
  });
  const { usePublishCatalogueDragState } = actualModule(hostFile, {
    "react-port": { useCallback: fn => fn, useContext: () => ({ catalogueDrag: true }), useEffect: () => {} },
    "@semio-tech/ui-react": { CATALOGUE_DRAG_MIME: work.mime },
    "camera-owner": {},
    "camera-math": camera,
    "shared": { clientPointOverRect: () => true },
  });
  const actions = [];
  let releaseLeave;
  const leave = new Promise(resolve => { releaseLeave = resolve; });
  const cameraRef = { current: work.camera };
  const host = usePublishCatalogueDragState({
    windowInstanceId: null,
    containerRef: { current: { getBoundingClientRect: () => ({ left: 12, top: 31, width: fixture.surface.width, height: fixture.surface.height }) } },
    cameraRef,
    dragOverStateRef: { current: null },
    dispatch(action, args) {
      actions.push({ action, args });
      return action === "canvasDragLeave" ? leave : undefined;
    },
  });
  const event = {
    clientX: work.point.x + 12,
    clientY: work.point.y + 31,
    dataTransfer: { types: work.types, getData: () => work.rawPayload },
    preventDefault() {},
  };
  host.handleDrop(event);
  assert.deepEqual(actions.map(row => row.action), ["canvasDragLeave"]);
  cameraRef.current = { x: 0, y: 0, zoom: 1 };
  releaseLeave();
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(actions[1], {
    action: "canvasDrop",
    args: { x: work.point.x, y: work.point.y, width: fixture.surface.width, height: fixture.surface.height,
      worldX: work.world.x, worldY: work.world.y, dragData: work.rawPayload },
  });
  assert.equal(actions.length, 2);
  console.log("Actual React catalogue drop source preserved the painted terminal point and leave-before-drop order.");
}

main().catch(error => {
  process.exitCode = 1;
  console.error(error);
});
