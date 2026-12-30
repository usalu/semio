import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { createRequire } from "node:module";
import { NodeIO } from "@gltf-transform/core";
import { exportPanelGlbV1 } from "./🧪️remodel-live-journey/📜️shell-steps.mjs";

test("the shell export registers the download before clicking the actual GLB panel action", async () => {
  const generated = fileURLToPath(new URL("🗑️generated/", import.meta.url));
  await mkdir(generated, { recursive: true });
  const directory = await mkdtemp(join(generated, "shell-glb-"));
  try {
    const grid = join(directory, "input.glb");
    execFileSync("repo", ["tools", "exec", "--light", "python", "--", "-I", fileURLToPath(new URL("🐍️export-grid-fixture.py", import.meta.url)), grid], { stdio: "pipe" });
    const bytes = await readFile(grid);
    const events = [];
    let accept;
    const pending = new Promise(resolve => { accept = resolve; });
    const got = { suggestedFilename: () => "grid.glb", saveAs: path => writeFile(path, bytes) };
    const session = {
      show: async id => { events.push(["show", id]); },
      page: {
        waitForEvent: event => { events.push(["wait", event]); return pending; },
        locator: selector => { events.push(["row", selector]); return { getByRole: (role, options) => { events.push(["role", role, options]); return { click: async () => { events.push(["click"]); accept(got); } }; } }; },
      },
    };
    const file = await exportPanelGlbV1(session, directory);
    assert.deepEqual(events, [["show", "remodeling.export"], ["row", '[id="panel:remodeling.export/remodeling-export.glb"]'], ["wait", "download"], ["role", "button", { name: "Export", exact: true }], ["click"]]);
    const doc = await new NodeIO().readBinary(new Uint8Array(file.bytes));
    const primitive = doc.getRoot().listMeshes()[0].listPrimitives()[0];
    assert.equal(primitive.getAttribute("POSITION").getCount(), 80320);
    assert.equal(primitive.getIndices().getCount() / 3, 159500);
  } finally { await rm(directory, { recursive: true, force: true }); }
});

test("both authored shell export steps use the GLB panel and validate the download", async () => {
  const ts = createRequire(import.meta.url)("typescript");
  const text = await readFile(new URL("🧪️remodel-live-journey/📜️shell-steps.mjs", import.meta.url), "utf8");
  const source = ts.createSourceFile("shell-steps.mjs", text, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  const found = new Map();
  const visit = node => {
    if (ts.isObjectLiteralExpression(node)) {
      const id = node.properties.find(property => ts.isPropertyAssignment(property) && property.name.getText(source) === "id");
      if (id && ts.isStringLiteral(id.initializer)) found.set(id.initializer.text, node.getText(source));
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
  for (const id of ["shell-export-finished", "shell-export-grid"]) {
    assert.match(found.get(id) ?? "", /exportPanelGlbV1\(session, out\)/u);
    assert.match(found.get(id) ?? "", /readGlb\(file\.bytes/u);
    assert.doesNotMatch(found.get(id) ?? "", /exportMediaFile/u);
  }
});
