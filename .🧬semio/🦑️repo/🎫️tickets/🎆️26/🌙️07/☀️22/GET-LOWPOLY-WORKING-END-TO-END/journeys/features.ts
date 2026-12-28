/** 🧩️ Browser journeys for the example gallery, primitive parameters, object transforms, gumball modes, clipboard and grouping, painting in 3D, colour and texture controls, PNG import, viewer mode, phone, keyboard and latency. */
import assert from "node:assert/strict";
import { assertSuccessfulImport } from "../import-notices.ts";
import { createHash } from "node:crypto";
import type { Instance, Journey, Kit, Seat, Vector } from "../lowpoly-journeys.ts";

type Named = Instance & { label: string };

export default (kit: Kit): Record<string, Journey> => {
  const { MODEL, VIEWER, matrix, sleep, until, timed, press, closePanels, command, utility, tool, engagement, scene, selection, bounds, textures, triangleCount, visibleTriangle, project, clickWorld, grip, settled, repainted, rendered, shot, boot, addPrimitiveFromCatalogue, pickObject, add, sub, times } = kit;
  const EXAMPLES: Record<string, RegExp> = { house: /house|haus/iu, tree: /tree|baum/iu, car: /\bcar\b|auto/iu, character: /character|figur|charakter/iu, crate: /crate|kiste/iu };
  const mod = process.platform === "darwin" ? "Meta" : "Control";
  const node = (key: string) => `[data-ui-node-key="${key}"]`;
  const field = (key: string) => `input[id$="${key}.input"]`;
  const instances = async (seat: Seat) => (await scene(seat)).instances as Named[];
  const count = async (seat: Seat) => (await instances(seat)).length;
  const meshes = (seat: Seat, host = MODEL) => seat.page.locator(host).first().getAttribute("data-meshes-json");
  const geometry = (state: Awaited<ReturnType<typeof scene>>) => JSON.stringify([state.instances, [...state.meshes].map(([id, mesh]) => [id, mesh.positions, mesh.indices])]);
  const transforms = async (seat: Seat) => JSON.stringify((await instances(seat)).map(entry => [entry.position, entry.rotation, entry.scale]));
  const shortcut = async (seat: Seat, keys: string) => {
    await seat.page.locator(MODEL).first().focus();
    await seat.page.keyboard.press(keys);
  };

  async function panel(seat: Seat, id: string, witness: string) {
    if (!(await seat.page.locator(witness).first().isVisible().catch(() => false))) await press(seat, `[id="framework.panel.${id}"]`);
    await seat.page.locator(witness).first().waitFor({ timeout: 30_000 });
  }
  async function commit(seat: Seat, key: string, value: string) {
    if (key.startsWith("primitive.")) {
      const section = '[data-slot="tree-section-row"][id$="lowpoly-play-inspector.primitive"]';
      await panel(seat, "inspection", section);
      const group = seat.page.locator(section).first();
      if (await group.getAttribute("aria-expanded") === "false") await group.click();
    } else {
      await panel(seat, "inspection", field(key));
    }
    const input = seat.page.locator(field(key)).first();
    await input.waitFor({ timeout: 30_000 });
    await input.fill(value);
    seat.committed = performance.now();
    await input.press("Enter");
  }
  async function history(seat: Seat, what: string, probe: () => Promise<string>, before: string, after: string) {
    assert.notEqual(after, before, `${what} changed nothing`);
    await timed(seat, `undo ${what}`, () => shortcut(seat, `${mod}+z`), () => until(`undo of ${what}`, async () => (await probe()) === before));
    await timed(seat, `redo ${what}`, () => shortcut(seat, `${mod}+Shift+z`), () => until(`redo of ${what}`, async () => (await probe()) === after));
  }
  /** 🧺️ Two objects, both selected, by shift-clicking their rows. */
  async function pair(seat: Seat) {
    await boot(seat);
    const initial = new Set((await instances(seat)).map(entry => entry.id));
    await kit.importCube(seat);
    const first = await until("the imported cube", async () => (await instances(seat)).find(entry => !initial.has(entry.id))?.id);
    await engagement(seat, "select-mesh");
    const beforeBox = new Set((await instances(seat)).map(entry => entry.id));
    await addPrimitiveFromCatalogue(seat, "box");
    const second = await until("the new box", async () => (await instances(seat)).find(entry => !beforeBox.has(entry.id))?.id);
    const row = (id: string) => `[data-slot="tree-item-row"]${node(`lowpoly-document.${id}`)}`;
    try {
      await panel(seat, "artifact", row(first!));
    } catch (error) {
      if (process.env.LOWPOLY_GROUP_DIAGNOSTIC === "1") {
        const windows = await seat.page.evaluate(() => Array.from(document.querySelectorAll<HTMLElement>("[data-tree-window-key]")).map(element => {
          const rect = element.getBoundingClientRect();
          const scroller = element.closest<HTMLElement>('[data-slot="scroll-area"]');
          return { key: element.getAttribute("data-tree-window-key"), path: element.getAttribute("data-tree-window-path"), total: element.getAttribute("data-tree-window-total"), offset: element.getAttribute("data-tree-window-offset"), length: element.getAttribute("data-tree-window-length"), rect: [rect.x, rect.y, rect.width, rect.height], scroll: scroller && [scroller.clientHeight, scroller.scrollHeight, scroller.scrollTop] };
        }));
        const rows = await seat.page.locator('[data-slot="tree-item-row"]').evaluateAll(elements => elements.slice(0, 20).map(element => {
          const rect = element.getBoundingClientRect(), style = getComputedStyle(element);
          return { key: element.getAttribute("data-ui-node-key"), visible: rect.width > 0 && rect.height > 0 && style.visibility !== "hidden" && style.display !== "none" };
        }));
        seat.notes.push(`group tree diagnostic: ${JSON.stringify({ first, second, objects: (await instances(seat)).map(entry => entry.id), windows, rows })}`);
      }
      throw error;
    }
    await seat.page.locator(row(first!)).first().click();
    await seat.page.locator(row(second!)).first().click({ modifiers: ["Shift"] });
    await until("two selected objects", async () => (await selection(seat)).selectedIds.length === 2);
    await closePanels(seat);
    return [first, second] as const;
  }


  const artifactFaceOwner: Journey = async seat => {
    await boot(seat);
    const original = (await instances(seat))[0];
    assert(original, "a boot object is required");
    const existing = new Set((await instances(seat)).map(entry => entry.id));
    await addPrimitiveFromCatalogue(seat, "plane");
    const target = await until("the separate plane", async () => (await instances(seat)).find(entry => !existing.has(entry.id)));
    const pane = await scene(seat);
    const plane = pane.meshes.get(target.meshId);
    assert(plane?.faceIds?.length, "the target plane has an authored face");
    const faceId = plane.faceIds[0]!;
    const row = (key: string) => seat.page.locator(`[data-slot="tree-item-row"]${node(key)}`).first();
    const targetKey = `lowpoly-document.${target.id}`;
    const group = row(`${targetKey}.face.group`);
    const face = row(`${targetKey}.face.${faceId}`);
    await panel(seat, "artifact", `[data-slot="tree-item-row"]${node(targetKey)}`);
    if (await row(targetKey).getAttribute("aria-expanded") !== "true") await row(targetKey).click();
    await group.waitFor({ timeout: 30_000 });
    if (await group.getAttribute("aria-expanded") !== "true") await group.click();
    await face.waitFor({ timeout: 30_000 });
    await row(`lowpoly-document.${original.id}`).click();
    await until("a different active mesh", async () => (await selection(seat)).activeObjectId === original.id);
    const meshOf = async (id: string) => {
      const current = await scene(seat);
      const instance = current.instances.find(entry => entry.id === id);
      return instance && current.meshes.get(instance.meshId);
    };
    const normal = (mesh: NonNullable<Awaited<ReturnType<typeof meshOf>>>) => {
      let sum: Vector = [0, 0, 0];
      for (let t = 0; t < (mesh.faceIds?.length ?? 0); t++) {
        if (mesh.faceIds![t] !== faceId) continue;
        const p = mesh.indices.slice(t * 3, t * 3 + 3).map(index => mesh.positions.slice(index * 3, index * 3 + 3) as Vector);
        sum = add(sum, kit.cross(sub(p[1]!, p[0]!), sub(p[2]!, p[0]!)));
      }
      const magnitude = Math.hypot(...sum);
      assert(magnitude > 0, "the authored plane face has nonzero area");
      return times(sum, 1 / magnitude);
    };
    const unrelated = await meshOf(original.id);
    assert(unrelated, "active mesh is resident");
    const before = normal(plane);
    await face.click({ button: "right" });
    const flip = seat.page.getByRole("menuitem", { name: /flip normal|normale umkehren/iu }).first();
    await timed(seat, "flip the named Artifact face", () => flip.click(), () => until("opposite winding on the named plane only", async () => {
      const after = await meshOf(target.id);
      return after !== undefined && kit.dot(normal(after), before) < -0.999;
    }));
    assert.deepEqual(await meshOf(original.id), unrelated, "the active mesh must remain unchanged");
    await shortcut(seat, `${mod}+z`);
    await until("undo the named flip", async () => {
      const after = await meshOf(target.id);
      return after !== undefined && kit.dot(normal(after), before) > 0.999;
    });
    assert.deepEqual(await meshOf(original.id), unrelated);
  };

  const gallery = (example: string): Journey => async seat => {
    await boot(seat);
    const picker = seat.page.locator('[id="playground.navbar.fixture"]');
    assert(await picker.count(), "no example picker is rendered in the top bar");
    const choose = async (name: string, act: (pick: () => Promise<void>, seen: () => Promise<boolean>) => Promise<unknown>) => {
      const before = await meshes(seat);
      await picker.click();
      await act(() => seat.page.getByRole("option", { name: EXAMPLES[name]! }).first().click(), () => until("another scene", async () => (await meshes(seat)) !== before && (await count(seat)) > 0));
    };
    if (example === "house") await choose("tree", async (pick, seen) => { await pick(); await seen(); });
    await choose(example, (pick, seen) => timed(seat, `open example ${example}`, pick, seen));
    await rendered(seat);
    await shot(seat, `gallery-${example}`);
  };

  const parameters: Journey = async seat => {
    await boot(seat);
    await addPrimitiveFromCatalogue(seat, "box");
    const beforeTorus = new Set((await instances(seat)).map(entry => entry.id));
    await addPrimitiveFromCatalogue(seat, "torus");
    const torusId = await until("the new torus", async () => (await instances(seat)).find(entry => !beforeTorus.has(entry.id))?.id);
    const added = await count(seat);
    const size = async () => JSON.stringify(bounds({ ...(await scene(seat)), instances: (await instances(seat)).filter(entry => entry.id === torusId) }).size.map(value => Math.round(value * 100)));
    const before = await size();
    await timed(seat, "primitive radius", () => commit(seat, "primitive.radius", "3"), () => until("a wider torus", async () => (await size()) !== before));
    const radius = await size();
    const triangles = async () => triangleCount(await scene(seat));
    const dense = await triangles();
    await commit(seat, "primitive.segments", "6");
    await until("fewer triangles", async () => (await triangles()) < dense);
    assert.notEqual(radius, before);
    assert.equal(await count(seat), added, "editing parameters changed the object count");
    const shown = await size();
    await boot(seat, () => seat.page.reload({ waitUntil: "commit" }));
    const torus = `[data-slot="tree-item-row"]${node(`lowpoly-document.${torusId}`)}`;
    await panel(seat, "artifact", torus);
    await seat.page.locator(torus).first().click();
    await until("the saved torus dimensions", async () => (await size()) === shown);
    try {
      await commit(seat, "primitive.radius", "2");
    } catch (error) {
      const row = seat.page.locator('[data-slot="tree-section-row"][id$="lowpoly-play-inspector.primitive"]').first();
      seat.notes.push("Primitive section after reload: " + JSON.stringify({
        expanded: await row.getAttribute("aria-expanded", { timeout: 1_000 }).catch(() => null),
        text: await row.textContent({ timeout: 1_000 }).catch(() => null),
      }));
      throw error;
    }
    await until("a narrower torus after the reload", async () => (await size()) !== shown);
    await shot(seat, "primitive-parameters");
  };

  const transformField: Journey = async seat => {
    await boot(seat);
    const before = await transforms(seat);
    await timed(seat, "position x field", () => commit(seat, "transform.position.x", "3"), () => until("x = 3", async () => Math.abs((await instances(seat))[0]!.position[0] - 3) < 1e-6));
    await commit(seat, "transform.scale.z", "2");
    await until("z scale 2", async () => (await instances(seat))[0]!.scale.includes(2));
    const after = await transforms(seat);
    await closePanels(seat);
    await shortcut(seat, `${mod}+z`);
    await history(seat, "typed move", () => transforms(seat), before, await until("one undone step", async () => { const now = await transforms(seat); return now !== after && now; }));
    await shot(seat, "transform-field");
  };

  const gumball = (mode: "move" | "rotate" | "scale"): Journey => async seat => {
    await boot(seat);
    await kit.importCube(seat);
    await pickObject(seat);
    await utility(seat, mode);
    const before = await transforms(seat);
    const { from, centre } = await grip(seat, mode);
    const to = { x: from.x + (mode === "rotate" ? 0 : from.x - centre.x), y: from.y + (mode === "rotate" ? 80 : from.y - centre.y) };
    await timed(seat, `gumball ${mode}`, async () => {
      await seat.page.mouse.down();
      await seat.page.mouse.move(to.x, to.y, { steps: 10 });
      await seat.page.mouse.up();
    }, () => until(`a ${mode} of the object`, async () => (await transforms(seat)) !== before));
    await history(seat, `gumball ${mode}`, () => transforms(seat), before, await transforms(seat));
    await shot(seat, `gumball-${mode}`);
  };

  const remove: Journey = async seat => {
    await boot(seat);
    await addPrimitiveFromCatalogue(seat, "box");
    await pickObject(seat);
    const before = String(await count(seat));
    await timed(seat, "delete", () => shortcut(seat, "Delete"), () => until("one object less", async () => (await count(seat)) === Number(before) - 1));
    await history(seat, "delete", async () => String(await count(seat)), before, String(await count(seat)));
    await shot(seat, "delete");
  };

  const copyPaste: Journey = async seat => {
    await boot(seat);
    await pickObject(seat);
    const before = String(await count(seat));
    await shortcut(seat, `${mod}+c`);
    await sleep(1_000);
    await timed(seat, "paste", () => shortcut(seat, `${mod}+v`), () => until("a pasted object", async () => (await count(seat)) === Number(before) + 1));
    await history(seat, "paste", async () => String(await count(seat)), before, String(await count(seat)));
    await shot(seat, "copy-paste");
  };

  const join: Journey = async seat => {
    await pair(seat);
    const triangles = triangleCount(await scene(seat));
    await timed(seat, "join", () => shortcut(seat, `${mod}+j`), () => until("one object", async () => (await count(seat)) === 1));
    assert.equal(triangleCount(await scene(seat)), triangles, "joining changed the triangles");
    await history(seat, "join", async () => String(await count(seat)), "2", "1");
    await shot(seat, "join");
  };

  const group: Journey = async seat => {
    const [first, second] = await pair(seat);
    const meshesLabel = seat.lang === "de" ? "Netze" : "Meshes";
    const meshesSection = `[data-slot="tree-section-row"]:has-text("${meshesLabel}")`;
    await panel(seat, "artifact", meshesSection);
    const tree = () => seat.page.locator('[data-slot="tree-item-row"][data-ui-node-key^="lowpoly-document."]').evaluateAll(elements => elements.map(element => element.getAttribute("data-ui-node-key")!));
    const before = new Set(await tree());
    let groupKey = "";
    await timed(seat, "group", () => command(seat, "groupObjects"), async () => {
      await closePanels(seat);
      await panel(seat, "artifact", meshesSection);
      groupKey = await until("a new group row", async () => (await tree()).find(key => !before.has(key)));
    });
    await seat.page.locator(node(groupKey)).first().click();
    await until("the group selects its two members", async () => {
      const ids = (await selection(seat)).selectedIds;
      return ids.length === 2 && [first, second].every(id => ids.some(selected => selected.includes(id)));
    });
    await closePanels(seat);
    await shortcut(seat, `${mod}+z`);
    await panel(seat, "artifact", meshesSection);
    await until("the group is undone and its two member rows are restored", async () => {
      const current = await tree();
      return !current.includes(groupKey) && [first, second].every(id => current.includes(`lowpoly-document.${id}`));
    });
    await closePanels(seat);
    await shortcut(seat, `${mod}+Shift+z`);
    await panel(seat, "artifact", node(groupKey));
    await seat.page.locator(node(groupKey)).first().click();
    await until("the restored group selects its members", async () => {
      const ids = (await selection(seat)).selectedIds;
      return ids.length === 2 && [first, second].every(id => ids.some(selected => selected.includes(id)));
    });
    await shot(seat, "group");
  };

  const mirrorOffset: Journey = async seat => {
    await boot(seat);
    await addPrimitiveFromCatalogue(seat, "box");
    await engagement(seat, "select-mesh");
    await closePanels(seat);
    const width = async () => bounds({ ...(await scene(seat)), instances: (await instances(seat)).slice(-1) }).size[0];
    const before = await width();
    await shortcut(seat, "m");
    await matrix.unfoldActionsRail(seat.page);
    const slider = seat.page.locator('[id$="lowpoly-mirror-offset"][role="slider"], [id$="lowpoly-mirror-offset"] [role="slider"]').first();
    await slider.waitFor({ timeout: 30_000 }).catch(() => assert.fail("the mirror operation offers no offset control"));
    await slider.focus();
    await timed(seat, "mirror offset preview", () => slider.press("End"), () => until("a mirrored copy beyond the offset plane", async () => (await width()) > before + 1));
    const preview = await width();
    await shortcut(seat, "Enter");
    await until("the confirmed mirror", async () => (await width()) === preview);
    await shot(seat, "mirror-offset");
  };

  /** 🧮️ Pixel signatures of every published texture, independent of PNG encoding. */
  async function texturePixels(seat: Seat, encoded: string): Promise<string> {
    const images = await seat.scratch.evaluate(async value => {
      const images: ({ width: number; height: number; bytes: number[] } | null)[] = [];
      for (const base64 of value.split("|")) {
        if (!base64) { images.push(null); continue; }
        const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${base64}`)).blob());
        const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
        context.drawImage(bitmap, 0, 0);
        images.push({ width: bitmap.width, height: bitmap.height, bytes: [...context.getImageData(0, 0, bitmap.width, bitmap.height).data] });
        bitmap.close();
      }
      return images;
    }, encoded);
    return images.map(image => image ? `${image.width}x${image.height}:${createHash("sha256").update(Buffer.from(image.bytes)).digest("hex")}` : "").join("|");
  }

  const paint3d: Journey = async seat => {
    await boot(seat);
    await press(seat, '[id="playground.navbar.modes.paint"]');
    await closePanels(seat);
    await rendered(seat);
    await tool(seat, "brush");
    await settled(seat);
    const initial = await scene(seat);
    const before = textures(initial);
    const beforePixels = await texturePixels(seat, before);
    const originalGeometry = geometry(initial);
    await seat.page.locator(MODEL).first().evaluate(host => {
      const records: string[] = [];
      const observer = new MutationObserver(changes => { for (const change of changes) if (change.oldValue !== null) records.push(change.oldValue); });
      observer.observe(host, { attributes: true, attributeFilter: ["data-meshes-json"], attributeOldValue: true });
      (window as any).__paintHistoryCapture = { observer, records };
    });
    const triangle = await visibleTriangle(seat);
    const towards = (corner: Vector) => add(triangle.centre, times(sub(corner, triangle.centre), 0.6));
    const from = await project(seat, towards(triangle.corners[0])), to = await project(seat, towards(triangle.corners[1]));
    await timed(seat, "3D stroke", async () => {
      await seat.page.mouse.move(from.x, from.y);
      await seat.page.mouse.down();
      await seat.page.mouse.move(to.x, to.y, { steps: 15 });
      await seat.page.mouse.up();
    }, () => until("a changed texture", async () => textures(await scene(seat)) !== before));
    await timed(seat, "undo 3D stroke", () => shortcut(seat, `${mod}+z`), () => until("undo of 3D stroke", async () => await texturePixels(seat, textures(await scene(seat))) === beforePixels));
    const recorded = await seat.page.evaluate(() => {
      const capture = (window as any).__paintHistoryCapture;
      for (const change of capture.observer.takeRecords()) if (change.oldValue !== null) capture.records.push(change.oldValue);
      capture.observer.disconnect();
      delete (window as any).__paintHistoryCapture;
      return capture.records as string[];
    });
    const samples = recorded.map(raw => (JSON.parse(raw) as { data: { paintTextureBase64?: string } }[]).map(entry => entry.data.paintTextureBase64 ?? "").join("|"));
    const committed = samples.at(-1);
    assert(committed, "no painted texture was published before undo");
    const committedPixels = await texturePixels(seat, committed);
    assert.notEqual(committedPixels, beforePixels, "the committed stroke changed no pixels");
    assert.equal(geometry(await scene(seat)), originalGeometry, "painting or undo changed geometry");
    await timed(seat, "redo 3D stroke", () => shortcut(seat, `${mod}+Shift+z`), () => until("redo of 3D stroke", async () => await texturePixels(seat, textures(await scene(seat))) === committedPixels));
    assert.equal(geometry(await scene(seat)), originalGeometry, "redo changed geometry");
    await shot(seat, "paint-3d");
  };

  /** 🟦️ Whether any texel of the published texture is near `rgb`. */
  async function hasColour(seat: Seat, rgb: number[]) {
    const data = textures(await scene(seat)).split("|")[0]!;
    return seat.scratch.evaluate(async ([base64, wanted]) => {
      const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${base64}`)).blob());
      const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
      context.drawImage(bitmap, 0, 0);
      const bytes = context.getImageData(0, 0, bitmap.width, bitmap.height).data;
      for (let at = 0; at < bytes.length; at += 4) if ((wanted as number[]).every((channel, part) => Math.abs(bytes[at + part]! - channel) <= 8)) return true;
      return false;
    }, [data, rgb] as const);
  }
  const hexField = 'input[data-ui-node-key$="hex"]';
  async function fillWith(seat: Seat, choose: () => Promise<unknown>, hex: string, label: string) {
    const rgb = [1, 3, 5].map(at => Number.parseInt(hex.slice(at, at + 2), 16));
    await panel(seat, "layers", node("lowpoly-layer:0"));
    const before = textures(await scene(seat));
    await choose();
    await until(`the colour field to hold ${hex}`, async () => (await seat.page.locator(hexField).first().inputValue()).toLowerCase() === hex);
    await closePanels(seat);
    await timed(seat, label, () => kit.paintFill(seat), () => until("a filled texture", async () => textures(await scene(seat)) !== before && (await hasColour(seat, rgb))));
  }

  const colourPicker: Journey = async seat => {
    await boot(seat);
    await fillWith(seat, async () => {
      const input = seat.page.locator(hexField).first();
      await input.waitFor({ timeout: 30_000 }).catch(() => assert.fail("the layers panel offers no colour picker"));
      await input.fill("#0000ff");
      await input.blur();
    }, "#0000ff", "fill with picked colour");
    await shot(seat, "colour-picker");
  };

  const palette: Journey = async seat => {
    await boot(seat);
    await fillWith(seat, async () => {
      const swatch = seat.page.locator('button[data-slot="color-swatch"][aria-label$="#1e88e5"]').first();
      await swatch.waitFor({ timeout: 30_000 }).catch(() => assert.fail("the layers panel offers no palette"));
      await swatch.click();
    }, "#1e88e5", "fill with palette colour");
    await shot(seat, "palette");
  };

  const textureSize: Journey = async seat => {
    await boot(seat);
    await panel(seat, "layers", node("lowpoly-layer:0"));
    const control = seat.page.locator('[id$="lowpoly-texture-size.input"], [data-ui-node-key="lowpoly-texture-size.input"]').first();
    assert(await control.count(), "the layers panel offers no texture size");
    const before = textures(await scene(seat));
    await control.click();
    await timed(seat, "texture size", () => seat.page.getByRole("option", { name: /512/u }).first().click(), () => until("another texture", async () => textures(await scene(seat)) !== before));
    await shot(seat, "texture-size");
  };

  const pngImport = (staged: boolean): Journey => async seat => {
    await boot(seat);
    const png = Buffer.from(await seat.scratch.evaluate(async staged => {
      const side = staged ? 256 : 64;
      const canvas = new OffscreenCanvas(side, side);
      const context = canvas.getContext("2d")!;
      context.fillStyle = "#00ff00";
      context.fillRect(0, 0, side, side);
      if (staged) {
        const half = side / 2;
        context.fillStyle = "#ff00ff";
        context.fillRect(half, 0, half, half);
        const noise = context.createImageData(side, half);
        let seed = 0x2468ace1;
        for (let at = 0; at < noise.data.length; at += 4) {
          seed ^= seed << 13;
          seed ^= seed >>> 17;
          seed ^= seed << 5;
          noise.data.set([seed & 255, (seed >>> 8) & 255, (seed >>> 16) & 255, 255], at);
        }
        context.putImageData(noise, 0, half);
      }
      const blob = await canvas.convertToBlob({ type: "image/png" });
      return [...new Uint8Array(await blob.arrayBuffer())];
    }, staged));
    if (staged) {
      assert(Math.ceil(png.length / 3) * 4 > 65_536, "the encoded fixture must cross the ordinary command limit");
      assert(png.length <= 8 * 1024 * 1024, "the fixture must fit the file picker");
    }
    const before = await scene(seat);
    const layer = staged ? "green-grid" : "green";
    seat.picker = { name: `${layer}.png`, bytes: png };
    await assertSuccessfulImport(seat.page, () => timed(seat, staged ? "staged PNG import" : "PNG import", () => command(seat, "loadPaintTextureRequest"), () => until("the imported texels", async () =>
      textures(await scene(seat)) !== textures(before) && await hasColour(seat, [0, 255, 0]) && (!staged || await hasColour(seat, [255, 0, 255])),
    )));
    assert.equal(seat.picker, null, "the file picker never opened");
    assert.equal(geometry(await scene(seat)), geometry(before), "importing a paint layer changed geometry");
    await panel(seat, "layers", node("lowpoly-layer:0"));
    await seat.page.getByText(layer, { exact: true }).first().waitFor({ timeout: 30_000 });
    await closePanels(seat);
    await shot(seat, staged ? "png-import-staged" : "png-import");
  };

  const viewer: Journey = async seat => {
    await boot(seat);
    const labels = (await instances(seat)).map(entry => entry.label);
    await press(seat, '[id="playground.navbar.roles.viewer"]');
    const host = seat.page.locator(VIEWER).first();
    await until("the viewer to show the document", async () => ((await host.getAttribute("data-instances-json")) ?? "").includes(labels[0]!));
    const before = await host.getAttribute("data-instances-json");
    await host.focus();
    await seat.page.keyboard.press("Delete");
    await sleep(2_000);
    assert.equal(await host.getAttribute("data-instances-json"), before, "the viewer edited the document");
    assert.equal(await seat.page.locator('[id="framework.panel.catalogue"]').count(), 0, "the viewer offers the catalogue");
    await shot(seat, "viewer");
  };

  const touchDevice = (name: "phone" | "tablet"): Journey => async seat => {
    const { page } = seat;
    const checkLayout = async () => {
      const viewport = page.viewportSize()!;
      const layout = await page.evaluate(() => ({
        width: window.innerWidth,
        scroll: document.documentElement.scrollWidth,
        points: navigator.maxTouchPoints,
      }));
      assert(layout.points > 0, "the browser has no touch input");
      assert(Math.abs(layout.width - viewport.width) <= 1, "the page did not adopt the device viewport");
      assert(layout.scroll <= layout.width + 1, `the ${name} page overflows by ${layout.scroll - layout.width} px`);
      await rendered(seat);
    };
    await boot(seat);
    await checkLayout();
    const at = await project(seat, (await visibleTriangle(seat)).centre);
    const selected = await timed(seat, "touch select", () => page.touchscreen.tap(at.x, at.y), () => until("a touch selection", async () => {
      const current = (await selection(seat)).selectedIds;
      return current.length === 1 ? current[0]! : null;
    }));
    await shot(seat, `${name}-touch`);
    if (name === "tablet") {
      const { width, height } = page.viewportSize()!;
      await page.setViewportSize({ width: height, height: width });
      await checkLayout();
      assert.deepEqual((await selection(seat)).selectedIds, [selected], "rotating the tablet retains selection");
      await shot(seat, "tablet-landscape");
    }
  };

  /** 🔁️ Time from one input to the next change of a published attribute, watched every frame. */
  async function tick(seat: Seat, name: string, attributes: string, act: () => Promise<unknown>) {
    const published = () => seat.page.evaluate(([selector, keys]) => keys!.split(" ").map(key => document.querySelector(selector!)?.getAttribute(key)).join("\n"), [MODEL, attributes] as const);
    const before = await published();
    await timed(seat, name, act, () => seat.page.waitForFunction(([selector, keys, old]) => keys!.split(" ").map(key => document.querySelector(selector!)?.getAttribute(key)).join("\n") !== old, [MODEL, attributes, before] as const, { polling: "raf", timeout: 15_000 }));
  }

  const latencySelect: Journey = async seat => {
    await boot(seat);
    await engagement(seat, "select-face");
    await closePanels(seat);
    const at = await project(seat, (await visibleTriangle(seat)).centre);
    const picked = (some: boolean, act: () => Promise<unknown>) => timed(seat, "selection", act, () => seat.page.waitForFunction(([selector, wanted]) => ((JSON.parse(document.querySelector(selector as string)?.getAttribute("data-selection-json") ?? "{}").componentIds?.length ?? 0) > 0) === wanted, [MODEL, some] as const, { polling: "raf", timeout: 15_000 }));
    for (let step = 0; step < 6; step += 1) {
      await picked(true, () => seat.page.mouse.click(at.x, at.y));
      await picked(false, () => shortcut(seat, "Alt+a"));
      await sleep(600);
    }
    await shot(seat, "latency-select");
  };

  const latencyDrag: Journey = async seat => {
    await boot(seat);
    await kit.importCube(seat);
    await pickObject(seat);
    await utility(seat, "move");
    const { from, centre } = await grip(seat, "move");
    await seat.page.mouse.move(from.x, from.y);
    await seat.page.mouse.down();
    const frame = () => seat.page.screenshot({ clip: { x: centre.x - 300, y: centre.y - 200, width: 600, height: 400 } });
    for (let step = 1; step <= 8; step += 1) {
      const before = await frame();
      await timed(seat, "drag tick (frame)", () => seat.page.mouse.move(from.x + ((from.x - centre.x) * step) / 2, from.y + ((from.y - centre.y) * step) / 2), () => until("a redrawn frame", async () => !(await frame()).equals(before), 15_000));
    }
    await seat.page.mouse.up();
    await shot(seat, "latency-drag");
  };

  const latencyStroke: Journey = async seat => {
    await boot(seat);
    await press(seat, '[id="playground.navbar.modes.paint"]');
    await closePanels(seat);
    await rendered(seat);
    await tool(seat, "brush");
    await settled(seat);
    const triangle = await visibleTriangle(seat);
    const from = await project(seat, add(triangle.centre, times(sub(triangle.corners[0], triangle.centre), 0.7)));
    const to = await project(seat, add(triangle.centre, times(sub(triangle.corners[1], triangle.centre), 0.7)));
    await seat.page.mouse.move(from.x, from.y);
    await seat.page.mouse.down();
    for (let step = 1; step <= 8; step += 1) await tick(seat, "stroke tick", "data-meshes-json", () => seat.page.mouse.move(from.x + ((to.x - from.x) * step) / 8, from.y + ((to.y - from.y) * step) / 8));
    await seat.page.mouse.up();
    await shot(seat, "latency-stroke");
  };

  const latencyExtrude: Journey = async seat => {
    await boot(seat);
    await kit.importCube(seat);
    await engagement(seat, "select-face");
    await closePanels(seat);
    await clickWorld(seat, (await visibleTriangle(seat)).centre);
    await until("a picked face", async () => (await selection(seat)).componentIds.length > 0);
    await tick(seat, "extrude start", "data-meshes-json", () => shortcut(seat, "e"));
    for (let step = 0; step < 8; step += 1) await tick(seat, "extrude tick", "data-meshes-json", () => shortcut(seat, "]"));
    await shortcut(seat, "Shift+Escape");
    await shot(seat, "latency-extrude");
  };

  return {
    ...Object.fromEntries(Object.keys(EXAMPLES).map(example => [`gallery-${example}`, gallery(example)])),
    "primitive-parameters": parameters,
    "transform-field": transformField,
    "gumball-mode-move": gumball("move"),
    "gumball-mode-rotate": gumball("rotate"),
    "gumball-mode-scale": gumball("scale"),
    "object-delete": remove,
    "object-copy-paste": copyPaste,
    "object-join": join,
    "object-group": group,
    "artifact-face-owner": artifactFaceOwner,
    "mirror-offset": mirrorOffset,
    "paint-3d": paint3d,
    "colour-picker": colourPicker,
    "colour-palette": palette,
    "texture-size": textureSize,
    "png-import": pngImport(false),
    "png-import-staged": pngImport(true),
    viewer,
    "phone-touch": touchDevice("phone"),
    "tablet-touch": touchDevice("tablet"),
    "latency-select": latencySelect,
    "latency-drag": latencyDrag,
    "latency-stroke": latencyStroke,
    "latency-extrude": latencyExtrude,
  };
};
