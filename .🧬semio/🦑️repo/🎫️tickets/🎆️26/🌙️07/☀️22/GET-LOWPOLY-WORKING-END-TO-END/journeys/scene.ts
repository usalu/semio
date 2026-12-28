/** 🌳️ Browser journeys for the object tree, paint layers, colours, UVs, history, persistence and the German UI.
 * @see ./scene.md */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Instance, Journey, Kit, Labelled, Mesh, Seat } from "../lowpoly-journeys.ts";

type Named = Instance & { label: string };
type Rgb = [number, number, number];
type Data = Mesh & { uvs?: number[]; edgeIsSeam?: number[] };

export default (kit: Kit): Record<string, Journey> => {
  const { MODEL, UV, root, sleep, until, timed, press, closePanels, command, paintFill, utility, tool, scene, selection, triangleCount, textures, visibleTriangle, clickWorld, pixels, grab, settled, rendered, repainted, shot, boot, engagement, addPrimitiveFromCatalogue } = kit;

  const RED: Rgb = [255, 64, 64];
  const WHITE: Rgb = [255, 255, 255];
  const BLENDED: Record<string, Rgb> = { multiply: [255, 16, 16], screen: [255, 112, 112], overlay: [255, 32, 32], add: [255, 128, 128], darken: RED, lighten: RED };
  const ARTIFACT = "framework.panel.artifact";
  const LAYERS = "framework.panel.layers";
  const INSPECTION = "framework.panel.inspection";

  const subset = join(root, "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any");
  const source = (path: string) => readFileSync(join(subset, path), "utf8");
  const pairs = (text: string, pattern: RegExp) => new Map([...text.matchAll(pattern)].map(match => [match[1]!, { en: match[2]!, de: match[3]! } as Labelled]));
  const terms = pairs(source("✏️editor/🗣️terminology/🦀️.rs"), /^\s*(\w+): native_en "([^"]*)", native_de "([^"]*)"/gmu);
  const faults = pairs(source("🧬️schema/⚠️faults/🦀️.rs"), /^\s*(\w+) => "[^"]+", "([^"]*)", "([^"]*)";/gmu);
  const term = (seat: Seat, key: string) => (assert(terms.has(key), `no authored label ${key}`), terms.get(key)![seat.lang]);

  const node = (key: string) => `[data-ui-node-key="${key}"]`;
  const objectRow = (id: string) => `[data-slot="tree-item-row"]${node(`lowpoly-document.${id}`)}`;
  const layerRow = (index: number) => node(`lowpoly-layer:${index}`);
  const mod = () => (process.platform === "darwin" ? "Meta" : "Control");

  const instances = async (seat: Seat) => (await scene(seat)).instances as Named[];
  const ids = async (seat: Seat) => (await instances(seat)).map(entry => entry.id);
  const names = async (seat: Seat) => (await instances(seat)).map(entry => entry.label);
  const mesh = async (seat: Seat, id: string) => {
    const state = await scene(seat);
    const instance = state.instances.find(entry => entry.id === id);
    assert(instance, `object ${id} is not published`);
    return state.meshes.get(instance.meshId) as Data;
  };
  const paint = async (seat: Seat) => textures(await scene(seat));

  async function openPanel(seat: Seat, id: string, witness: string) {
    if (!(await seat.page.locator(witness).first().isVisible().catch(() => false))) await press(seat, `[data-slot="panel-tab-button"][id="${id}"], [id="${id}"]`);
    await until(`panel ${id}`, async () => seat.page.locator(witness).first().isVisible());
  }
  const openTree = (seat: Seat) => openPanel(seat, ARTIFACT, node("lowpoly-play-document"));
  const openLayers = (seat: Seat) => openPanel(seat, LAYERS, layerRow(0));

  async function textureSignature(seat: Seat, encoded: string) {
    const images = await seat.scratch.evaluate(async value => {
      const out: ({ width: number; height: number; bytes: number[] } | null)[] = [];
      for (const data of value.split("|")) {
        if (!data) { out.push(null); continue; }
        const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
        const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
        context.drawImage(bitmap, 0, 0);
        out.push({ width: bitmap.width, height: bitmap.height, bytes: [...context.getImageData(0, 0, bitmap.width, bitmap.height).data] });
        bitmap.close();
      }
      return out;
    }, encoded);
    return images.map(image => image ? `${image.width}x${image.height}:${createHash("sha256").update(Buffer.from(image.bytes)).digest("hex")}` : "").join("|");
  }

  async function history(seat: Seat, what: string, probe: () => Promise<unknown>, before: unknown, after: unknown) {
    const paintStroke = what === "brush stroke" || what === "eraser stroke";
    const equals = (wanted: unknown) => async () => JSON.stringify(await probe()) === JSON.stringify(wanted);
    assert.notDeepEqual(after, before, `${what} changed nothing`);
    const observed = paintStroke ? await paint(seat) : "";
    if (paintStroke) await seat.page.evaluate(selector => {
      const records: string[] = [];
      const collect = (changes: MutationRecord[]) => {
        for (const change of changes) {
          if (change.type === "attributes" && (change.target as Element).matches(selector) && change.oldValue !== null) records.push(change.oldValue);
          for (const node of change.removedNodes) if (node instanceof Element) {
            const host = node.matches(selector) ? node : node.querySelector(selector);
            const raw = host?.getAttribute("data-meshes-json");
            if (raw !== null && raw !== undefined) records.push(raw);
          }
        }
      };
      const observer = new MutationObserver(collect);
      observer.observe(document.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-meshes-json"], attributeOldValue: true });
      (window as any).__uvPaintHistory = { observer, records, collect };
    }, MODEL);
    await seat.page.locator(MODEL).first().focus();
    await timed(seat, `undo ${what}`, () => seat.page.keyboard.press(`${mod()}+z`), () => until(`undo of ${what}`, equals(before)));
    if (paintStroke) {
      const records = await seat.page.evaluate(() => {
        const capture = (window as any).__uvPaintHistory;
        capture.collect(capture.observer.takeRecords());
        capture.observer.disconnect();
        delete (window as any).__uvPaintHistory;
        return capture.records as string[];
      });
      const last = records.at(-1);
      const encoded = last ? (JSON.parse(last) as { data: { paintTextureBase64?: string } }[]).map(entry => entry.data.paintTextureBase64 ?? "").join("|") : observed;
      const expected = await textureSignature(seat, encoded);
      assert.notEqual(expected, await textureSignature(seat, before as string), "the stroke changed no pixels");
      await timed(seat, `redo ${what}`, () => seat.page.keyboard.press(`${mod()}+Shift+z`), () => until(`redo of ${what}`, async () => await textureSignature(seat, await paint(seat)) === expected));
    } else await timed(seat, `redo ${what}`, () => seat.page.keyboard.press(`${mod()}+Shift+z`), () => until(`redo of ${what}`, equals(after)));
  }

  async function texture(seat: Seat, colour: Rgb = RED, at: [number, number] = [0.5, 0.5], index = 0) {
    const state = await scene(seat);
    const base64 = state.meshes.get(state.instances[index]!.meshId)?.paintTextureBase64;
    assert(base64, "no paint texture is published");
    return seat.scratch.evaluate(async ([data, wanted, uv]) => {
      const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
      const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
      context.drawImage(bitmap, 0, 0);
      const bytes = context.getImageData(0, 0, bitmap.width, bitmap.height).data;
      const near = (offset: number, rgb: number[]) => rgb.every((channel, part) => Math.abs(bytes[offset + part]! - channel) <= 2);
      let hit = 0, painted = 0;
      for (let offset = 0; offset < bytes.length; offset += 4) {
        if (near(offset, wanted as number[])) hit += 1;
        if (!near(offset, [255, 255, 255])) painted += 1;
      }
      const [u, v] = uv as number[];
      const offset = (Math.min(bitmap.height - 1, Math.floor((1 - v!) * bitmap.height)) * bitmap.width + Math.min(bitmap.width - 1, Math.floor(u! * bitmap.width))) * 4;
      return { share: hit / (bytes.length / 4), painted: painted / (bytes.length / 4), at: [bytes[offset]!, bytes[offset + 1]!, bytes[offset + 2]!] };
    }, [base64, colour, at] as const);
  }
  const covered = (seat: Seat, colour: Rgb, name: string) => until(`${name}: the texture to be ${colour.join(",")}`, async () => (await texture(seat, colour)).share > 0.95);

  async function fillActive(seat: Seat) {
    await paintFill(seat);
    await openLayers(seat);
  }
  const layerTexts = async (seat: Seat) => (await seat.page.locator(`[data-ui-node-key^="lowpoly-layer:"]`).allInnerTexts()).map(text => text.replace(/\s+/gu, " ").trim());
  const layerState = async (seat: Seat) => ({ rows: await layerTexts(seat), paint: await paint(seat) });
  const layerOp = (seat: Seat, key: string) => press(seat, node(`lowpoly-layer-op:${key}`));
  async function blendWith(seat: Seat, mode: string) {
    await seat.page.locator(`[id$="lowpoly-layer-field:blend.input"], ${node("lowpoly-layer-field:blend.input")}`).first().click();
    await seat.page.getByRole("option", { name: term(seat, `blend_${mode}`), exact: true }).first().click();
  }
  async function selectLayer(seat: Seat, index: number) {
    await press(seat, layerRow(index));
    await until(`layer ${index} to be active`, async () => (await seat.page.locator(`${layerRow(index)}[aria-selected="true"]`).count()) > 0);
  }
  async function commit(seat: Seat, key: string, value: string) {
    const input = seat.page.locator(`input${node(key)}, ${node(key)} input`).first();
    await input.waitFor({ timeout: 30_000 });
    await input.fill(value);
    await input.press("Enter");
  }

  async function redBase(seat: Seat) {
    await boot(seat);
    await openLayers(seat);
    await fillActive(seat);
    await covered(seat, RED, "base fill");
  }
  async function twoLayers(seat: Seat) {
    await redBase(seat);
    await layerOp(seat, "add");
    await until("a second layer", async () => (await layerTexts(seat)).length === 2);
    await selectLayer(seat, 1);
    await fillActive(seat);
    await selectLayer(seat, 1);
  }
  async function multiplied(seat: Seat) {
    await twoLayers(seat);
    await blendWith(seat, "multiply");
    await covered(seat, BLENDED.multiply!, "multiply");
  }

  async function paintMode(seat: Seat) {
    await boot(seat);
    await kit.importCube(seat);
    await press(seat, '[id="playground.navbar.modes.paint"]');
    await seat.page.locator(`${UV} canvas`).first().waitFor({ timeout: 60_000 });
    await closePanels(seat);
    await rendered(seat, UV, 200);
    await settled(seat, UV);
    await settled(seat);
  }
  const uvFrames = new WeakMap<Seat, { left: number; top: number; width: number; height: number }>();
  /** 🖼️ Calibrates from the rendered texture square, independent of the canvas camera and device pixel ratio. */
  async function uvFrame(seat: Seat) {
    const cached = uvFrames.get(seat);
    if (cached) return cached;
    const image = await grab(seat, UV);
    const rect = await seat.scratch.evaluate(async base64 => {
      const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${base64}`)).blob());
      const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
      context.drawImage(bitmap, 0, 0);
      const data = context.getImageData(0, 0, bitmap.width, bitmap.height).data;
      const find = (red: boolean) => {
        let left = bitmap.width, right = -1, top = bitmap.height, bottom = -1, count = 0;
        for (let y = 0; y < bitmap.height; y++) for (let x = 0; x < bitmap.width; x++) {
          const at = (y * bitmap.width + x) * 4;
          const [r, g, b] = [data[at]!, data[at + 1]!, data[at + 2]!];
          if (red ? r > 180 && g < 170 && b < 170 : r > 248 && g > 248 && b > 245) {
            left = Math.min(left, x); right = Math.max(right, x); top = Math.min(top, y); bottom = Math.max(bottom, y); count++;
          }
        }
        return { left, top, width: right - left + 1, height: bottom - top + 1, count };
      };
      const choices = [find(false), find(true)].filter(r => r.width > 40 && r.height > 40 && Math.abs(r.width - r.height) < Math.max(r.width, r.height) * 0.03 && r.count > r.width * r.height * 0.2);
      return { rect: choices.sort((a, b) => b.count - a.count)[0], width: bitmap.width, height: bitmap.height };
    }, image.toString("base64"));
    assert(rect.rect, "the rendered UV texture square could not be calibrated");
    const box = (await seat.page.locator(`${UV} canvas`).first().boundingBox())!;
    const frame = { left: box.x + rect.rect.left * box.width / rect.width, top: box.y + rect.rect.top * box.height / rect.height, width: rect.rect.width * box.width / rect.width, height: rect.rect.height * box.height / rect.height };
    uvFrames.set(seat, frame);
    return frame;
  }
  async function uvPoint(seat: Seat, u: number, v: number) {
    const frame = await uvFrame(seat);
    return { x: frame.left + u * frame.width, y: frame.top + (1 - v) * frame.height };
  }
  async function uvDrag(seat: Seat, from: [number, number], to: [number, number]) {
    const start = await uvPoint(seat, ...from);
    const end = await uvPoint(seat, ...to);
    await seat.page.mouse.move(start.x, start.y);
    await seat.page.mouse.down();
    await seat.page.mouse.move(end.x, end.y, { steps: 20 });
    await seat.page.mouse.up();
  }
  async function uvClick(seat: Seat, u: number, v: number) {
    const at = await uvPoint(seat, u, v);
    await seat.page.mouse.click(at.x, at.y);
  }
  async function arm(seat: Seat, id: "brush" | "eraser" | "fill" | "eyedropper") {
    await tool(seat, id);
    await closePanels(seat);
  }
  async function measure(seat: Seat, id: string) {
    const control = seat.page.locator(`[id$="${id}"]`).first();
    if (!(await control.isVisible().catch(() => false))) await seat.page.locator('[id$="lowpolyMain.measures.unfold"]').evaluate(element => (element as HTMLElement).click());
    await control.waitFor({ timeout: 30_000 });
    return control;
  }
  async function stroke(seat: Seat) {
    const before = await paint(seat);
    await timed(seat, "uv stroke", () => uvDrag(seat, [0.3, 0.5], [0.7, 0.5]), () => until("a painted texture", async () => (await paint(seat)) !== before));
    return { before, after: await paint(seat) };
  }

  async function added(seat: Seat, kind: string) {
    const known = await ids(seat);
    await addPrimitiveFromCatalogue(seat, kind);
    const id = (await ids(seat)).find(entry => !known.includes(entry));
    assert(id, "the added object has no new id");
    return id;
  }
  async function rowAction(seat: Seat, id: string, key: string) {
    await openTree(seat);
    await seat.page.locator(objectRow(id)).first().hover();
    await seat.page.locator(objectRow(id)).first().getByRole("button", { name: term(seat, key), exact: true }).first().click();
  }
  async function rowMenu(seat: Seat, id: string, key: string) {
    await openTree(seat);
    await seat.page.locator(objectRow(id)).first().click({ button: "right" });
    await seat.page.locator('[role="menuitem"]').filter({ hasText: term(seat, key) }).first().click();
  }
  async function selectRow(seat: Seat, id: string) {
    await openTree(seat);
    await seat.page.locator(objectRow(id)).first().click();
    await until(`object ${id} to be selected`, async () => (await selection(seat)).selectedIds.some(entry => entry.endsWith(id)));
  }
  const offers = async (seat: Seat, id: string, key: string) => (await seat.page.locator(objectRow(id)).first().getByRole("button", { name: term(seat, key), exact: true }).count()) > 0;
  const refused = (seat: Seat) => until("the locked notice", async () => (await seat.page.locator("[data-semio-transient-notice]").allInnerTexts()).join(" ").includes(faults.get("ObjectLocked")![seat.lang]), 15_000);
  async function reloaded(seat: Seat) {
    await sleep(3_000);
    seat.latencies.push({ name: "reload", ms: await boot(seat, () => seat.page.reload({ waitUntil: "commit" })) });
  }

  const blend = (mode: string): Journey => async seat => {
    await twoLayers(seat);
    const before = await layerState(seat);
    const view = await settled(seat);
    await timed(seat, `blend ${mode}`, () => blendWith(seat, mode), () => covered(seat, BLENDED[mode]!, mode));
    await until("the layer row to name the mode", async () => (await layerTexts(seat))[1]!.includes(term(seat, `blend_${mode}`)));
    if (mode !== "darken" && mode !== "lighten") await repainted(seat, view);
    await history(seat, `blend ${mode}`, () => layerState(seat), before, await layerState(seat));
    await shot(seat, `layers-blend-${mode}`);
  };

  const treeStructure: Journey = async seat => {
    await boot(seat);
    const [id] = await ids(seat);
    await openTree(seat);
    const name = (await names(seat))[0]!;
    await until(`the object row to show ${name}`, async () => (await seat.page.locator(objectRow(id!)).first().innerText()).includes(name));
    const faces = new Set((await mesh(seat, id!)).faceIds).size;
    const group = (part: string) => seat.page.locator(node(`lowpoly-document.${id}.${part}.group`)).first();
    for (const [part, key] of [["vertex", "vertices"], ["edge", "edges"], ["face", "faces"]] as const) await until(`the ${part} group`, async () => (await group(part).innerText()).includes(term(seat, key)));
    assert((await group("face").innerText()).includes(String(faces)), `the face group does not count ${faces}`);
    await shot(seat, "tree-structure");
  };

  const treeSelect: Journey = async seat => {
    await boot(seat);
    await engagement(seat, "select-mesh");
    await closePanels(seat);
    const box = await added(seat, "box");
    const before = await settled(seat);
    await selectRow(seat, box);
    const [other] = await ids(seat);
    assert(!(await selection(seat)).selectedIds.some(entry => entry.endsWith(other!)), "the other object is selected too");
    await repainted(seat, before, 30);
    await shot(seat, "tree-select");
  };

  const treeRename: Journey = async seat => {
    await boot(seat);
    const [id] = await ids(seat);
    const before = await names(seat);
    await openPanel(seat, INSPECTION, node("lowpoly-play-inspector.object.name.input"));
    await timed(seat, "rename", () => commit(seat, "lowpoly-play-inspector.object.name.input", "Dach Ärker"), () => until("the new name", async () => (await names(seat))[0] === "Dach Ärker"));
    await openTree(seat);
    await until("the tree row to show the name", async () => (await seat.page.locator(objectRow(id!)).first().innerText()).includes("Dach Ärker"));
    await history(seat, "rename", () => names(seat), before, await names(seat));
    await shot(seat, "tree-rename");
  };

  const treeDuplicate: Journey = async seat => {
    await boot(seat);
    const [id] = await ids(seat);
    await selectRow(seat, id!);
    await closePanels(seat);
    const before = await ids(seat);
    const view = await settled(seat);
    const triangles = triangleCount(await scene(seat));
    const own = (await mesh(seat, id!)).indices.length / 3;
    await seat.page.locator(MODEL).first().focus();
    await timed(seat, "duplicate", () => seat.page.keyboard.press(`${mod()}+d`), () => until("a copy", async () => (await ids(seat)).length === before.length + 1));
    await repainted(seat, view);
    assert.equal(triangleCount(await scene(seat)), triangles + own, "the copy has other geometry");
    await history(seat, "duplicate", () => ids(seat), before, await ids(seat));
    await shot(seat, "tree-duplicate");
  };

  const treeReorder: Journey = async seat => {
    await boot(seat);
    const box = await added(seat, "box");
    const before = await ids(seat);
    const target = before.indexOf(box) - 1;
    await timed(seat, "move up", () => rowMenu(seat, box, "move_up"), () => until("the box one place up", async () => (await ids(seat)).indexOf(box) === target));
    const top = async (id: string) => (await seat.page.locator(objectRow(id)).first().boundingBox())!.y;
    await until("the tree rows in the new order", async () => (await top(box)) < (await top(before[target]!)));
    await history(seat, "reorder", () => ids(seat), before, await ids(seat));
    await shot(seat, "tree-reorder");
  };

  const treeHide: Journey = async seat => {
    await boot(seat);
    const [id] = await ids(seat);
    const before = await settled(seat);
    await rowAction(seat, id!, "hide_object");
    await until("the row to offer Show", () => offers(seat, id!, "show_object"));
    await closePanels(seat);
    await repainted(seat, before, 500);
    await until("the hidden object to leave the scene", async () => !(await ids(seat)).includes(id!));
    const hidden = await settled(seat);
    await shot(seat, "tree-hide");
    await rowAction(seat, id!, "show_object");
    await closePanels(seat);
    await repainted(seat, hidden, 500);
    assert((await ids(seat)).includes(id!), "the object did not return");
  };

  const treeLock: Journey = async seat => {
    await boot(seat);
    await engagement(seat, "select-mesh");
    await closePanels(seat);
    const box = await added(seat, "box");
    await rowAction(seat, box, "lock_object");
    await until("the row to offer Unlock", () => offers(seat, box, "unlock_object"));
    await selectRow(seat, box);
    await closePanels(seat);
    const before = await ids(seat);
    const view = await settled(seat);
    seat.expected.push(/deleteSelection refused/u);
    await seat.page.locator(MODEL).first().focus();
    await seat.page.keyboard.press("Delete");
    await refused(seat);
    assert.deepEqual(await ids(seat), before, "a locked object was deleted");
    assert((await pixels(seat, await grab(seat, MODEL), view)).changed < 500, "the refused delete repainted the scene");
    await shot(seat, "tree-lock");
    await rowAction(seat, box, "unlock_object");
    await selectRow(seat, box);
    await closePanels(seat);
    await seat.page.locator(MODEL).first().focus();
    await timed(seat, "delete", () => seat.page.keyboard.press("Delete"), () => until("the box to go", async () => !(await ids(seat)).includes(box)));
    await repainted(seat, view);
    await history(seat, "delete", () => ids(seat), before, await ids(seat));
  };

  const layersOpacity: Journey = async seat => {
    await redBase(seat);
    const before = await layerState(seat);
    const view = await settled(seat);
    await timed(seat, "opacity", () => seat.page.locator(`[id$="lowpoly-layer-field:opacity.input"], ${node("lowpoly-layer-field:opacity.input")}`).first().click(), () => covered(seat, [255, 160, 160], "half opacity"));
    await repainted(seat, view);
    await history(seat, "opacity", () => layerState(seat), before, await layerState(seat));
    await shot(seat, "layers-opacity");
  };

  const layersVisible: Journey = async seat => {
    await multiplied(seat);
    const before = await layerState(seat);
    const view = await settled(seat);
    await timed(seat, "hide layer", () => layerOp(seat, "visible"), () => covered(seat, RED, "hidden layer"));
    await repainted(seat, view);
    await until("the row to offer Show", async () => (await seat.page.locator(node("lowpoly-layer-op:visible")).first().innerText()).includes(term(seat, "layer_show")));
    await history(seat, "layer visibility", () => paint(seat), before.paint, await paint(seat));
    await shot(seat, "layers-visible");
  };

  const layersRenameMove: Journey = async seat => {
    await multiplied(seat);
    const initial = await layerTexts(seat);
    await commit(seat, "lowpoly-layer-field:rename.input", "Über");
    await until("the renamed layer", async () => (await layerTexts(seat))[1]!.includes("Über"));
    await history(seat, "layer rename", () => layerTexts(seat), initial, await layerTexts(seat));
    await selectLayer(seat, 1);
    const before = await layerState(seat);
    await layerOp(seat, "down");
    await until("the layer at the bottom", async () => (await layerTexts(seat))[0]!.includes("Über"));
    await covered(seat, RED, "multiply at the bottom over white");
    await history(seat, "layer move", () => layerState(seat), before, await layerState(seat));
    await shot(seat, "layers-rename-move");
  };

  const layersDuplicate: Journey = async seat => {
    await redBase(seat);
    const before = await layerState(seat);
    await layerOp(seat, "duplicate");
    await until("two layers", async () => (await layerTexts(seat)).length === 2);
    await history(seat, "layer duplicate", () => layerTexts(seat), before.rows, await layerTexts(seat));
    await selectLayer(seat, 1);
    await blendWith(seat, "multiply");
    await covered(seat, BLENDED.multiply!, "the duplicate holds the pixels");
    await shot(seat, "layers-duplicate");
  };

  const layersRemove = (op: "delete" | "merge" | "clear", colour: Rgb, count: number): Journey => async seat => {
    await multiplied(seat);
    const before = await layerState(seat);
    const view = await settled(seat);
    await timed(seat, `layer ${op}`, () => layerOp(seat, op), () => until(`${count} layers after ${op}`, async () => (await layerTexts(seat)).length === count && (await texture(seat, colour)).share > 0.95));
    if (op !== "merge") await repainted(seat, view);
    await history(seat, `layer ${op}`, () => layerState(seat), before, await layerState(seat));
    await shot(seat, `layers-${op}`);
  };

  const brush: Journey = async seat => {
    await paintMode(seat);
    await arm(seat, "brush");
    const view = await settled(seat);
    const uv = await settled(seat, UV);
    const thin = await stroke(seat);
    assert.deepEqual((await texture(seat, RED, [0.5, 0.5])).at, RED, "the stroke centre is not the paint colour");
    assert.deepEqual((await texture(seat, RED, [0.5, 0.85])).at, WHITE, "the stroke painted far from the path");
    const narrow = (await texture(seat)).painted;
    await repainted(seat, view, 30);
    await repainted(seat, uv, 300, UV);
    await history(seat, "brush stroke", () => paint(seat), thin.before, thin.after);
    await seat.page.keyboard.press(`${mod()}+z`);
    await until("the stroke to be gone", async () => (await paint(seat)) === thin.before);
    const slider = (await measure(seat, "lowpoly-measure-brush-size")).locator('[role="slider"]').or(seat.page.locator('[id$="lowpoly-measure-brush-size"][role="slider"]')).first();
    await slider.focus();
    for (let step = 0; step < 32; step += 1) await slider.press("ArrowRight");
    await until("brush size 48", async () => (await slider.getAttribute("aria-valuenow")) === "48");
    await stroke(seat);
    assert((await texture(seat)).painted > narrow * 2, "a brush three times as wide did not paint more than twice the area");
    await shot(seat, "paint-brush");
  };

  const paintToolScope: Journey = async seat => {
    await paintMode(seat);
    await tool(seat, "eraser", UV);
    await tool(seat, "fill");
    await closePanels(seat);
    await uvClick(seat, 0.5, 0.5);
    await covered(seat, RED, "the app-wide fill armed in 3D works in UV");
    const filled = await texture(seat);
    await tool(seat, "eraser", UV);
    await press(seat, '[id="playground.navbar.modes.edit"]');
    await seat.page.locator(UV).first().waitFor({ state: "hidden" });
    await until("the app-wide eraser stays armed in Edit", async () => (await selection(seat)).transformMode === "eraser");
    await press(seat, '[id="playground.navbar.modes.paint"]');
    await seat.page.locator(UV).first().waitFor();
    await until("the app-wide eraser stays armed in Paint", async () => (await selection(seat)).transformMode === "eraser");
    await closePanels(seat);
    const { centre, vertex } = await kit.visibleTriangle(seat);
    const end = kit.add(centre, kit.times(kit.sub(vertex, centre), 0.4));
    const from = await kit.project(seat, centre);
    const to = await kit.project(seat, end);
    await seat.page.mouse.move(from.x, from.y);
    await seat.page.mouse.down();
    await seat.page.mouse.move(to.x, to.y, { steps: 12 });
    await seat.page.mouse.up();
    await until("the app-wide eraser armed in UV removes a local stroke in 3D", async () => {
      const current = await texture(seat);
      return current.painted > 0 && current.painted < filled.painted;
    });
    await shot(seat, "paint-tool-scope");
  };

  const windowUtilityScope: Journey = async seat => {
    await paintMode(seat);
    await utility(seat, "move");
    const uvWindow = seat.page.locator(UV).first().locator('xpath=ancestor::*[@data-slot="window"][1]');
    const armed = (id: string) => uvWindow.locator(`[id="${id}"]`).first();
    const group = uvWindow.locator('[id$=".group.group:uv"]').first();
    const selectUvUtility = async (id: string) => {
      const button = armed(id);
      if (!(await button.isVisible())) await group.click();
      await button.click();
      await until(`${id} is armed in the UV window`, async () => (await button.getAttribute("aria-pressed")) === "true");
    };
    await selectUvUtility("uvLasso");
    assert.equal((await selection(seat)).activeUtility, "move", "UV lasso must leave the 3D move utility armed");
    await utility(seat, "rotate");
    assert.equal(await armed("uvLasso").getAttribute("aria-pressed"), "true", "3D rotate must leave UV lasso armed");
    await tool(seat, "fill", UV);
    if (!(await armed("uvLasso").isVisible())) await group.click();
    assert.equal(await armed("uvLasso").getAttribute("aria-pressed"), "true", "the app-wide fill must leave UV lasso armed");
    await selectUvUtility("uvSelect");
    await until("the UV utility leaves the app-wide fill and 3D rotate armed", async () => {
      const state = await selection(seat);
      return state.transformMode === "fill" && state.activeUtility === "rotate";
    });
    await closePanels(seat);
    await uvClick(seat, 0.5, 0.5);
    await covered(seat, RED, "the app-wide fill still paints after changing a local UV utility");
  };

  const eraser: Journey = async seat => {
    await paintMode(seat);
    await arm(seat, "fill");
    await uvClick(seat, 0.5, 0.5);
    await covered(seat, RED, "fill");
    await arm(seat, "eraser");
    const uv = await settled(seat, UV);
    const erased = await stroke(seat);
    assert.deepEqual((await texture(seat, RED, [0.5, 0.5])).at, WHITE, "the eraser left paint");
    await repainted(seat, uv, 300, UV);
    await history(seat, "eraser stroke", () => paint(seat), erased.before, erased.after);
    await shot(seat, "paint-eraser");
  };

  const fillClick: Journey = async seat => {
    await paintMode(seat);
    await arm(seat, "fill");
    const view = await settled(seat);
    const before = await paint(seat);
    await timed(seat, "uv fill click", () => uvClick(seat, 0.5, 0.5), () => covered(seat, RED, "fill click"));
    await repainted(seat, view);
    await history(seat, "fill", () => paint(seat), before, await paint(seat));
    await shot(seat, "paint-fill-click");
  };

  const fillFace: Journey = async seat => {
    await paintMode(seat);
    await arm(seat, "fill");
    const scope = await measure(seat, "lowpoly-measure-fill-scope");
    await scope.click();
    await seat.page.locator(`[role="option"][data-value="face"], [role="option"]:has-text("${term(seat, "fill_scope_face")}")`).first().click();
    const data = await mesh(seat, (await ids(seat))[0]!);
    const corners = data.indices.slice(0, 3).map(index => [data.uvs![index * 2]!, data.uvs![index * 2 + 1]!]);
    const centre: [number, number] = [(corners[0]![0]! + corners[1]![0]! + corners[2]![0]!) / 3, (corners[0]![1]! + corners[1]![1]! + corners[2]![1]!) / 3];
    const before = await paint(seat);
    await timed(seat, "face fill", () => uvClick(seat, ...centre), () => until("a filled face", async () => (await paint(seat)) !== before));
    const filled = await texture(seat, RED, centre);
    assert.deepEqual(filled.at, RED, "the clicked face is not filled");
    assert(filled.share < 0.9, `a face fill covered ${filled.share} of the texture`);
    await history(seat, "face fill", () => paint(seat), before, await paint(seat));
    await shot(seat, "paint-fill-face");
  };

  const colours: Journey = async seat => {
    await multiplied(seat);
    await press(seat, '[id="playground.navbar.modes.paint"]');
    await seat.page.locator(`${UV} canvas`).first().waitFor({ timeout: 60_000 });
    await closePanels(seat);
    await settled(seat, UV);
    await arm(seat, "eyedropper");
    const sampled = await paint(seat);
    await uvClick(seat, 0.5, 0.5);
    await sleep(1_000);
    assert.equal(await paint(seat), sampled, "the eyedropper painted");
    await openLayers(seat);
    await selectLayer(seat, 1);
    await blendWith(seat, "normal");
    await covered(seat, RED, "normal again");
    await closePanels(seat);
    await arm(seat, "fill");
    const normal = await paint(seat);
    await timed(seat, "fill with sampled colour", () => uvClick(seat, 0.5, 0.5), () => covered(seat, BLENDED.multiply!, "the sampled colour"));
    await history(seat, "fill with sampled colour", () => paint(seat), normal, await paint(seat));
    await shot(seat, "paint-colours");
  };

  /** 📦️ A cube whose six faces initially overlap in UV, unlike the unwrap atlas. */
  async function overlappingUvCube(seat: Seat) {
    const vertices = kit.CUBE.map(point => `v ${point.join(" ")}`);
    const uv = ["vt 0.1 0.1", "vt 0.9 0.1", "vt 0.9 0.9", "vt 0.1 0.9"];
    const faces = kit.CUBE_QUADS.map(quad => `f ${quad.map((vertex, at) => `${vertex}/${at + 1}`).join(" ")}`);
    const before = JSON.stringify((await mesh(seat, (await ids(seat))[0]!)).uvs);
    seat.picker = { name: "overlapping-uv.obj", bytes: Buffer.from(["o UV cube", ...vertices, ...uv, ...faces, ""].join("\n")) };
    await command(seat, "loadMeshRequest", { mode: "replace" });
    await until("the UV fixture", async () => (await instances(seat)).length === 1 && triangleCount(await scene(seat)) === 12 && seat.picker === null && JSON.stringify((await mesh(seat, (await ids(seat))[0]!)).uvs) !== before);
    return (await ids(seat))[0]!;
  }

  const unwrap: Journey = async seat => {
    await paintMode(seat);
    const sphere = await overlappingUvCube(seat);
    const before = (await mesh(seat, sphere)).uvs;
    const uv = await settled(seat, UV);
    await timed(seat, "unwrap", () => command(seat, "unwrapActive"), () => until("new texture coordinates", async () => JSON.stringify((await mesh(seat, sphere)).uvs) !== JSON.stringify(before)));
    await closePanels(seat);
    const after = (await mesh(seat, sphere)).uvs!;
    assert(after.length > 0 && after.every(value => value >= -1e-4 && value <= 1.0001), "the unwrap leaves the unit square");
    await repainted(seat, uv, 100, UV);
    await history(seat, "unwrap", async () => (await mesh(seat, sphere)).uvs, before, after);
    await shot(seat, "uv-unwrap");
  };

  const seam: Journey = async seat => {
    await boot(seat);
    await kit.importCube(seat);
    await press(seat, '[id="playground.navbar.modes.paint"]');
    await seat.page.locator(`${UV} canvas`).first().waitFor({ timeout: 60_000 });
    await closePanels(seat);
    await settled(seat, UV);
    const [id] = await ids(seat);
    const seams = async () => (await mesh(seat, id!)).edgeIsSeam!.filter(Boolean).length;
    await utility(seat, "move");
    await engagement(seat, "select-edge");
    await closePanels(seat);
    await clickWorld(seat, (await visibleTriangle(seat)).edge);
    await until("a picked edge", async () => (await selection(seat)).componentIds.length > 0);
    const before = await seams();
    const uv = await settled(seat, UV);
    await timed(seat, "mark seam", () => command(seat, "markUvSeam", { seam: "true" }), () => until("a seam", async () => (await seams()) > before));
    await closePanels(seat);
    await repainted(seat, uv, 10, UV);
    const marked = await seams();
    await history(seat, "mark seam", seams, before, marked);
    await command(seat, "clearSeam");
    await until("no more seam", async () => (await seams()) === before);
    await closePanels(seat);
    await history(seat, "clear seam", seams, marked, before);
    await shot(seat, "uv-seam");
  };

  const reloadTree: Journey = async seat => {
    await boot(seat);
    const [first] = await ids(seat);
    const box = await added(seat, "box");
    await openPanel(seat, INSPECTION, node("lowpoly-play-inspector.object.name.input"));
    await commit(seat, "lowpoly-play-inspector.object.name.input", "Erhalten");
    await until("the new name", async () => (await names(seat)).includes("Erhalten"));
    await closePanels(seat);
    const target = (await ids(seat)).indexOf(box) - 1;
    await rowMenu(seat, box, "move_up");
    await until("the box one place up", async () => (await ids(seat)).indexOf(box) === target);
    await rowAction(seat, first!, "lock_object");
    await until("the lock", () => offers(seat, first!, "unlock_object"));
    await closePanels(seat);
    const before = await instances(seat);
    await reloaded(seat);
    assert.deepEqual(await instances(seat), before, "objects after reload");
    await openTree(seat);
    assert(await offers(seat, first!, "unlock_object"), "the local lock did not survive the reload");
    await shot(seat, "reload-tree");
  };

  const reloadLayers: Journey = async seat => {
    await multiplied(seat);
    await commit(seat, "lowpoly-layer-field:rename.input", "Erhalten");
    await until("the renamed layer", async () => (await layerTexts(seat))[1]!.includes("Erhalten"));
    const before = await layerState(seat);
    await closePanels(seat);
    await reloaded(seat);
    await openLayers(seat);
    assert.deepEqual(await layerState(seat), before, "layers after reload");
    await covered(seat, BLENDED.multiply!, "after reload");
    await rendered(seat);
    await shot(seat, "reload-layers");
  };

  const reloadUv: Journey = async seat => {
    await paintMode(seat);
    const sphere = await overlappingUvCube(seat);
    const initial = JSON.stringify((await mesh(seat, sphere)).uvs);
    await command(seat, "unwrapActive");
    await until("new texture coordinates", async () => JSON.stringify((await mesh(seat, sphere)).uvs) !== initial);
    await closePanels(seat);
    const before = (await mesh(seat, sphere)).uvs;
    await reloaded(seat);
    assert.deepEqual((await mesh(seat, sphere)).uvs, before, "texture coordinates after reload");
    await shot(seat, "reload-uv");
  };

  const german: Journey = async seat => {
    const de: Seat = { ...seat, lang: "de" };
    await boot(de);
    const [id] = await ids(de);
    const absent = async (keys: string[]) => {
      const text = await de.page.locator('[data-slot="panel"]:visible').allInnerTexts().then(parts => parts.join(" "));
      for (const key of keys) assert(!text.includes(terms.get(key)!.en), `English "${terms.get(key)!.en}" in the German panel`);
      return text;
    };
    await openTree(de);
    for (const key of ["hide_object", "lock_object"]) await until(`the object row to offer "${term(de, key)}"`, () => offers(de, id!, key), 20_000);
    let text = await absent(["vertices", "edges", "faces", "meshes"]);
    for (const key of ["vertices", "edges", "faces", "meshes"]) assert(text.includes(term(de, key)), `the tree lacks "${term(de, key)}"`);
    await shot(de, "german-tree");
    await openLayers(de);
    text = await absent(["paint_layers", "layer_active", "layer_add", "layer_delete", "layer_merge", "layer_opacity", "blend_mode", "blend_normal"]);
    for (const key of ["paint_layers", "layer_active", "layer_add", "layer_delete", "layer_merge", "layer_opacity", "blend_mode", "blend_normal"]) assert(text.includes(term(de, key)), `the layers panel lacks "${term(de, key)}"`);
    await shot(de, "german-layers");
    await openPanel(de, INSPECTION, node("lowpoly-play-inspector.object.name.input"));
    text = await absent(["smooth_shading", "surface_area", "triangles"]);
    for (const key of ["smooth_shading", "surface_area", "triangles"]) assert(text.includes(term(de, key)), `the inspector lacks "${term(de, key)}"`);
    await shot(de, "german-inspector");
  };

  return {
    "tree-structure": treeStructure,
    "tree-select": treeSelect,
    "tree-rename": treeRename,
    "tree-duplicate": treeDuplicate,
    "tree-reorder": treeReorder,
    "tree-hide": treeHide,
    "tree-lock": treeLock,
    ...Object.fromEntries(Object.keys(BLENDED).map(mode => [`layers-blend-${mode}`, blend(mode)])),
    "layers-opacity": layersOpacity,
    "layers-visible": layersVisible,
    "layers-rename-move": layersRenameMove,
    "layers-duplicate": layersDuplicate,
    "layers-delete": layersRemove("delete", RED, 1),
    "layers-merge": layersRemove("merge", BLENDED.multiply!, 1),
    "layers-clear": layersRemove("clear", RED, 2),
    "paint-brush": brush,
    "paint-eraser": eraser,
    "paint-fill-click": fillClick,
    "paint-tool-scope": paintToolScope,
    "window-utility-scope": windowUtilityScope,
    "paint-fill-face": fillFace,
    "paint-colours": colours,
    "uv-unwrap": unwrap,
    "uv-seam": seam,
    "reload-tree": reloadTree,
    "reload-layers": reloadLayers,
    "reload-uv": reloadUv,
    "german-panels": german,
  };
};
