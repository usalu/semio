/** 🖌️ Runs the settled drawing and exact-history gate through stock Firefox BiDi. */
import assert from "node:assert/strict";
import sharp from "sharp";

type Evaluate = (source: string) => Promise<unknown>;
type Driver = {
  evaluate: Evaluate;
  input: (actions: object[]) => Promise<unknown>;
  click: (selector: string, label: string) => Promise<void>;
};
type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
const composite = '[data-surface-id$=":raster-composite"]';
const editor = '[role="application"][data-pixel-editing], [role="application"][aria-label="Image editor"]';
const timeout = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

export async function verifyFirefoxBidiDrawing(driver: Driver, originalKeys: string, initial: Pixels): Promise<void> {
  const { evaluate, input, click } = driver;
  const surface = `document.querySelector(${JSON.stringify(composite)})`;
  const layers = `JSON.parse(${surface}?.getAttribute("data-layers-json") ?? "[]")`;
  const id = await evaluate(`${layers}.find(row => row.imageKey && !${originalKeys}.includes(row.imageKey))?.id ?? null`);
  assert.equal(typeof id, "string", "The imported pixel layer has an identity");
  const row = `(() => {
    const key = ${JSON.stringify(id)};
    const matches = [...document.querySelectorAll('[role="treeitem"]')].filter(node =>
      (node.getAttribute("data-ui-node-key") === key || node.id.endsWith("/" + key)) && node.getClientRects().length);
    return matches.length === 1 ? matches[0] : null;
  })()`;
  const panel = `[...document.querySelectorAll('[role="tab"],button')].find(node => (node.getAttribute("aria-label") ?? node.textContent?.trim()) === "Artifact" && node.getClientRects().length)`;
  const image = `${surface}?.querySelector(${JSON.stringify(editor)})`;
  const wait = async (condition: string, message: string) => {
    if (await evaluate(`window.__h.until(() => !!(${condition}), ${timeout})`) === true) return;
    const state = await evaluate(`JSON.stringify({
      layer: ${JSON.stringify(id)},
      keys: ${layers}.slice(0, 10).map(row => ({ id: row.id, hasImage: !!row.imageKey })),
      rows: [...document.querySelectorAll('[role="treeitem"]')].slice(0, 12).map(node => ({
        id: node.id, key: node.getAttribute("data-ui-node-key"), visible: !!node.getClientRects().length,
      })),
      windows: [...document.querySelectorAll("[data-tree-window-key]")].slice(0, 8).map(node => ({
        key: node.getAttribute("data-tree-window-key"), total: node.getAttribute("data-tree-window-total"),
        length: node.getAttribute("data-tree-window-length"), height: node.getBoundingClientRect().height,
      })),
      panel: ["aria-selected","aria-pressed","aria-expanded"].map(attribute => (${panel})?.getAttribute(attribute)),
      tool: ${surface}?.getAttribute("data-scene-utility"),
      health: window.__h.faults(),
    })`).catch(() => undefined);
    assert.fail(`${message}${state ? ". " + String(state) : ""}`);
  };
  const focus = async (element: string) => {
    assert.equal(await evaluate(`(() => { const element = ${element}; element?.focus(); return !!element && document.activeElement === element; })()`), true);
  };
  const key = async (value: string, repeat = 1) => {
    const actions = Array.from({ length: repeat }, () => [{ type: "keyDown", value }, { type: "keyUp", value }]).flat();
    await input([{ type: "key", id: "keys", actions }]);
  };
  const sourceKey = async () => evaluate(`${layers}.find(row => row.id === ${JSON.stringify(id)})?.imageKey ?? null`);
  const changed = async (previous: unknown) => wait(
    `${layers}.some(row => row.id === ${JSON.stringify(id)} && row.imageKey && row.imageKey !== ${JSON.stringify(previous)})`,
    "The edit published a new image key",
  );
  const read = async (): Promise<Pixels> => {
    const data = await evaluate(`(async () => {
      const file = await window.__h.exportAs("PNG");
      if (!file) return null;
      return new Promise((ok, fail) => {
        const reader = new FileReader();
        reader.onload = () => ok(reader.result);
        reader.onerror = () => fail(reader.error);
        reader.readAsDataURL(file[1]);
      });
    })()`);
    assert.ok(typeof data === "string" && data.startsWith("data:image/png;base64,"), "The active document exports a PNG");
    return sharp(Buffer.from(data.split(",")[1]!, "base64")).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  };
  const sameSize = (result: Pixels) => assert.deepEqual(
    [result.info.width, result.info.height, result.info.channels], [initial.info.width, initial.info.height, 4],
  );

  if (!await evaluate(`!!(${row}) || (${panel})?.matches('[aria-selected="true"],[aria-pressed="true"],[aria-expanded="true"]')`)) {
    await focus(panel);
    await key("\uE007");
  }
  await wait(`(${row})`, "The imported pixel layer is visible in the tree");
  await focus(row);
  await key("\uE007");
  await wait(`(${row})?.getAttribute("aria-selected") === "true"`, "The imported layer is selected");
  console.log("Firefox selected the imported Raster layer");
  await focus(panel);
  await key("\uE007");
  await focus(image);
  await key("b");
  await wait(`${surface}?.matches('[data-scene-utility="paintBrush"]:not([data-tool-transition])')`, "Brush activation settled");
  await focus(image);
  await key("\uE014", 40);
  const before = await sourceKey();
  await key("\uE007");
  await changed(before);
  const keyboard = await read();
  sameSize(keyboard);
  assert.ok(!keyboard.data.equals(initial.data), "The keyboard mark changes pixels");
  const keyboardKey = await sourceKey();

  const point = JSON.parse(String(await evaluate(`JSON.stringify((() => {
    const bounds = ${surface}?.querySelector("canvas")?.getBoundingClientRect();
    if (!bounds || bounds.width <= 40 || bounds.height <= 40) return null;
    const x = Math.round(bounds.x + bounds.width * .48), y = Math.round(bounds.y + bounds.height * .48);
    return ${image}?.contains(document.elementFromPoint(x, y)) ? { x, y } : null;
  })())`))) as { x: number; y: number } | null;
  assert.ok(point, "The pointer reaches a visible image editor");
  const { x, y } = point;
  await input([{ type: "pointer", id: "mouse", parameters: { pointerType: "mouse" }, actions: [
    { type: "pointerMove", x: x - 6, y: y - 6 }, { type: "pointerDown", button: 0 },
    ...Array.from({ length: 6 }, (_, index) => ({ type: "pointerMove", x: x - 4 + index * 2, y: y - 4 + index * 2 })),
    { type: "pointerUp", button: 0 },
  ] }]);
  await changed(keyboardKey);
  const painted = await read();
  sameSize(painted);
  assert.ok(!painted.data.equals(keyboard.data), "The pointer stroke changes pixels");
  const paintedKey = await sourceKey();

  await click('[role=menubar] button', "Edit");
  await wait('[...document.querySelectorAll("[role=menu] [role^=menuitem]")].some(row => row.textContent?.includes("Undo") && row.getClientRects().length)', "Undo is available");
  await click('[role=menu] [role^=menuitem]', "Undo");
  await changed(paintedKey);
  const undone = await read();
  sameSize(undone);
  assert.ok(undone.data.equals(keyboard.data), "Undo restores the entire keyboard-mark image");
  await click('[role=menubar] button', "Edit");
  await wait('[...document.querySelectorAll("[role=menu] [role^=menuitem]")].some(row => row.textContent?.includes("Redo") && row.getClientRects().length)', "Redo is available");
  await click('[role=menu] [role^=menuitem]', "Redo");
  await changed(keyboardKey);
  const redone = await read();
  sameSize(redone);
  assert.ok(redone.data.equals(painted.data), "Redo restores the entire pointer-stroke image");
}
