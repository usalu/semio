#!/usr/bin/env bun
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { artifactDockSelector, artifactObjectRowSelector } from "./cad-materials-plane-ui.mjs";
import { close, session, shape, sleep } from "./production/checks-lib.mjs";
import { finishBoxWithPointer } from "./production/box-height-browser.mjs";
import boxInventory from "./production/cad-brep-box-tree.json" with { type: "json" };

const root = process.argv[2];
const release = process.env.CAD_EXPECTED_RELEASE;
const digests = new Map([
  ["index.html", process.env.CAD_EXPECTED_INDEX_SHA256],
  ["semio-site.json", process.env.CAD_EXPECTED_PACKED_SHA256],
]);
assert.ok(root, "Pass the private site root");
assert.match(release ?? "", /^[0-9a-f]{12}$/u);
for (const [file, hash] of digests) {
  assert.match(hash ?? "", /^[0-9a-f]{64}$/u);
  assert.equal(createHash("sha256").update(await readFile(join(root, file))).digest("hex"), hash);
}
const { server, origin } = await serveStaticSite(root);
let s;
let phase = "open exact site";
const evidence = { release, phases: [], errors: [] };

async function until(read, ok) {
  const end = Date.now() + 12000;
  let observed;
  do {
    observed = await read();
    if (ok(observed)) return observed;
    await sleep(120);
  } while (Date.now() < end);
  throw new Error(`${phase} timed out: ${JSON.stringify(observed).slice(0, 1200)}`);
}

try {
  s = await session(`${origin}/?plugin=cad&role=editor&example=default`);
  const { page } = s;
  page.setDefaultTimeout(12000);
  await s.open();
  const host = page.locator(shape);
  const scene = () => host.evaluate(node => JSON.parse(node.dataset.instancesJson ?? "[]"));
  const ids = async () => (await scene()).map(row => row.id);
  const original = await ids();

  phase = "draw one owned Box through public input";
  await page.keyboard.press("Shift+B");
  await until(s.step, step => /first corner/iu.test(step));
  await s.click(95, 320);
  await until(s.step, step => /opposite corner/iu.test(step));
  await s.click(150, 342);
  await until(s.step, step => /height/iu.test(step));
  const box = await finishBoxWithPointer(s, { x: 150, y: 342 }, original, ids);
  const object = box.ids.find(id => !original.includes(id));
  assert.ok(object);
  const source = (await scene()).find(row => row.id === object)?.componentSource;
  assert.match(source?.handle ?? "", /^[0-9a-f]{64}$/u);
  assert.match(source?.revision ?? "", /^[0-9a-f]{64}$/u);
  evidence.phases.push({ phase, object, source });

  phase = "expand Artifact topology by keyboard";
  const dock = page.locator(artifactDockSelector);
  if (!await dock.isVisible()) await page.locator('[data-slot=panel-tab-button][id="framework.panel.artifact"]').click();
  const open = async row => {
    await row.waitFor({ state: "visible" });
    if (await row.getAttribute("aria-expanded") !== "true") {
      await row.evaluate(element => element.scrollIntoView({ block: "center", inline: "nearest" }));
      await row.focus();
      await row.press("ArrowRight");
      await row.and(page.locator('[aria-expanded="true"]')).waitFor({ state: "visible" });
    }
  };
  const collapse = async row => {
    await row.focus();
    await row.press("ArrowLeft");
    await row.and(page.locator('[aria-expanded="false"]')).waitFor({ state: "visible" });
  };
  const raw = key => `[role=treeitem][data-ui-node-key=${JSON.stringify(key)}]`;
  const scoped = (parent, key) => `[role=treeitem][id^=${JSON.stringify(parent + "␟")}][data-ui-node-key=${JSON.stringify(key)}]`;
  const firstOwnedRow = async (parent, keyPrefix, position) => {
    const parentId = await parent.getAttribute("id");
    const level = Number(await parent.getAttribute("aria-level"));
    assert.ok(parentId && Number.isInteger(level) && level > 0, "A topology parent must have an address and level");
    const prefix = keyPrefix ? `[data-ui-node-key^=${JSON.stringify(keyPrefix)}]` : "";
    const positionFilter = position ? `[aria-posinset="${position}"]` : "";
    return page.locator(`[role=treeitem][id^=${JSON.stringify(parentId + "␟")}][aria-level="${level + 1}"]${prefix}${positionFilter}`).first();
  };
  const topologyTitle = async (row, kind) => {
    await row.waitFor({ state: "visible" });
    const text = await row.locator("[data-slot=tree-label]").innerText();
    assert.match(text.trim(), new RegExp(`^${kind} [1-9][0-9]*$`, "u"));
    return text.trim();
  };
  const objectRow = page.locator(artifactObjectRowSelector(object));
  await open(objectRow);
  const branch = page.locator(scoped(await objectRow.getAttribute("id"), "brep"));
  await open(branch);
  const branchId = await branch.getAttribute("id");
  const groups = {};
  for (const [key, name] of [["solids", "Solids"], ["shells", "Shells"], ["faces", "Faces"], ["loops", "Loops"], ["coedges", "Coedges"], ["edges", "Edges"], ["vertices", "Vertices"]]) {
    const group = page.locator(scoped(branchId, key));
    await group.waitFor({ state: "visible" });
    assert.match(await group.innerText(), new RegExp(name, "u"));
    groups[key] = group;
  }
  const inventory = {};
  for (const [key, count] of Object.entries(boxInventory)) {
    await open(groups[key]);
    const child = await firstOwnedRow(groups[key], "");
    await child.waitFor({ state: "visible" });
    inventory[key] = Number(await child.getAttribute("aria-setsize"));
    assert.equal(inventory[key], count, `The Box ${key} window must report its full inventory`);
    await collapse(groups[key]);
  }
  evidence.phases.push({ phase, inventory });

  await open(groups.solids);
  let nested = await firstOwnedRow(groups.solids, "entity-", 1);
  const lineage = [];
  for (const word of ["Solid", "Shell", "Face", "Loop", "Edge", "Vertex"]) {
    lineage.push(await topologyTitle(nested, word));
    if (word !== "Vertex") {
      await open(nested);
      nested = page.locator(scoped(await nested.getAttribute("id"),
        word === "Edge" ? `brep:${object}:solids-0-0-0-0-0-0` : "use-0"));
    }
  }
  evidence.phases.push({ phase, lineage });
  await collapse(groups.solids);

  phase = "inspect canonical Coedge, Edge and Vertex ownership";
  const canonical = {};
  for (const [group, kind, keyPrefix] of [
    ["coedges", "Coedge", "entity-"],
    ["edges", "Edge", object + ".edge."],
    ["vertices", "Vertex", object + ".vertex."],
  ]) {
    await open(groups[group]);
    const entity = await firstOwnedRow(groups[group], keyPrefix);
    canonical[group] = await topologyTitle(entity, kind);
    if (group === "coedges") {
      const coedgeId = await entity.getAttribute("id");
      const position = Number(await entity.getAttribute("aria-posinset"));
      assert.ok(Number.isInteger(position) && position > 0, "A canonical coedge must expose its group position");
      await open(entity);
      const edge = page.locator(scoped(coedgeId, "use-0"));
      await topologyTitle(edge, "Edge");
      const incidences = [];
      for (const [index, target] of [[1, "Loop"], [2, "Coedge"], [3, "Coedge"]]) {
        const leaf = page.locator(scoped(coedgeId, `brep:${object}:coedges-${position - 1}-${index}`));
        incidences.push(await topologyTitle(leaf, target));
      }
      assert.notEqual(incidences[1], incidences[2], "A box loop has distinct next and previous coedges");
      canonical.coedgeIncidences = incidences;
    }
    await collapse(groups[group]);
  }
  evidence.phases.push({ phase, canonical });

  phase = "select canonical Face by persistent guest identity";
  await open(groups.faces);
  const facesId = await groups.faces.getAttribute("id");
  const faces = page.locator(`[role=treeitem][id^=${JSON.stringify(facesId + "␟")}][data-ui-node-key^=${JSON.stringify(object + ".face.")}]`);
  const face = faces.first();
  await face.waitFor({ state: "visible" });
  const key = await face.getAttribute("data-ui-node-key");
  const [component, handle, label, revision] = key.split("~");
  assert.ok(component.startsWith(object + ".face."));
  const index = Number(component.slice((object + ".face.").length));
  const references = await host.evaluate((node, id) => {
    const object = JSON.parse(node.dataset.instancesJson).find(row => row.id === id);
    const crop = JSON.parse(node.dataset.meshesJson).find(row => row.id === object.meshId);
    return typeof crop?.data === "string" ? JSON.parse(crop.data).componentReferences?.face : crop?.data?.componentReferences?.face;
  }, object);
  assert.ok(Number.isInteger(index) && index >= 0);
  assert.equal(label, references?.[index]);
  assert.deepEqual({ handle, revision }, source);
  await face.focus();
  await face.press("Enter");
  await page.locator(raw(key)).and(page.locator('[aria-selected="true"]')).waitFor({ state: "visible" });
  const selected = await until(
    () => host.evaluate(node => JSON.parse(node.dataset.selectionJson ?? "{}")),
    state => state.componentSelectionIds?.includes(key) === true,
  );
  evidence.phases.push({ phase, component, label, selected: true, viewportMode: selected.selectionMode });
  assert.equal(await s.stopped(), null);
} catch (error) {
  evidence.errors.push({ phase, message: error.message, logs: s?.logs.slice(-12) });
  throw error;
} finally {
  console.log(JSON.stringify(evidence));
  await s?.close();
  await close();
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
}
