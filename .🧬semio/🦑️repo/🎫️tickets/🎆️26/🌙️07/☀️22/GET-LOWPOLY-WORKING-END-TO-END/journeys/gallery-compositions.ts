/** 🏡 Opens and round-trips the two composed gallery documents. */
import assert from "node:assert/strict";
import { join } from "node:path";
import type { Instance, Journey, Kit, Seat } from "../lowpoly-journeys.ts";

type Named = Instance & { label: string };
type Spec = { example: string; name: string };
type Source = { objects: { name: string }[]; components?: Spec[] };
const examples = "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples";
const directories: Record<string, string> = { tree: "🌳️tree", house: "🏠️house", car: "🚗️car", character: "🤖️character", crate: "📦️crate", "forest-pavilion": "🌲️forest-pavilion", "market-square": "🏘️market-square" };

function createGalleryChecks(kit: Kit) {
  const load = async (id: string): Promise<Source> => Bun.file(join(kit.root, examples, directories[id]!, "🖼️assets/🎬️scene.json")).json();
  const expected = async (id: string) => {
    const source = await load(id);
    const groups = new Map<string, string[]>();
    const names = source.objects.map(object => object.name);
    for (const component of source.components ?? []) {
      const children = component.example === "hexagonal-cut-concrete-forest-left"
        ? ["Hexagonal Cut Concrete Forest Left"] : (await load(component.example)).objects.map(object => object.name);
      const members = children.map(name => `${component.name} / ${name}`);
      groups.set(component.name, members);
      names.push(...members);
    }
    return { names, groups };
  };
  const snapshot = async (seat: Seat) => {
    const count = await kit.until("the snapshot instance roster", async () => (await kit.sceneTopology(seat))?.instances.length);
    const state = await renderedScene(seat, count);
    return (state.instances as Named[]).map(instance => {
      const mesh = state.meshes.get(instance.meshId);
      assert(mesh && mesh.indices.length && mesh.positions.length && mesh.paintTextureBase64, `${instance.label}: missing painted mesh`);
      return { label: instance.label, position: instance.position, rotation: instance.rotation, scale: instance.scale, positions: mesh.positions, indices: mesh.indices, uvs: mesh.uvs, paint: mesh.paintTextureBase64 };
    }).sort((a, b) => a.label.localeCompare(b.label));
  };
  const galleryOption = async (seat: Seat, id: string, touch = false) => {
    const { label } = await import(join(kit.root, examples, directories[id]!, "🟦️.ts"));
    const picker = seat.page.locator('[id="playground.navbar.fixture"]');
    if (touch) await picker.tap(); else await picker.click();
    const option = seat.page.getByRole("option", { name: label[seat.lang], exact: true });
    assert.equal(await option.count(), 1, `${id}: localized gallery option`);
    return option;
  };
  const open = async (seat: Seat, id: string, count: number, touch = false) => {
    const option = await galleryOption(seat, id, touch);
    const state = await kit.timed(seat, "open " + id, () => touch ? option.tap() : option.click(), () => renderedScene(seat, count));
    const actual = (state.instances as Named[]).map(instance => instance.label).sort();
    const wanted = await expected(id);
    assert.deepEqual(actual, [...wanted.names].sort(), `${id}: all local and referenced members`);
    await snapshot(seat);
    await kit.rendered(seat);
    return wanted;
  };
  const action = async (seat: Seat, kind: "export" | "import") => {
    const labels = { en: { export: "Export Document", import: "Import Document" }, de: { export: "Dokument exportieren", import: "Dokument importieren" } };
    await seat.page.keyboard.press("Escape");
    await seat.page.evaluate(() => { if (document.activeElement instanceof HTMLElement) document.activeElement.blur(); document.body.focus(); });
    await seat.page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    await seat.page.locator('[role="dialog"] [data-slot="command-input"]').first().fill(labels[seat.lang][kind]);
    await seat.page.locator(`[role="option"][data-command-item-id$="editor.${kind}ArtifactDocument"]`).click({ timeout: 20_000 });
  };
  const verifyGroups = (text: string, groups: Map<string, string[]>, instances: Named[], root?: { name: string; local: string[] }) => {
    const records = [...text.matchAll(/\{\s*id=("(?:\\.|[^"\\])*"|[^\s}]+)\s+name=("(?:\\.|[^"\\])*"|[^\s]+)\s+members=\[([^\]]*)\]\s*\}/gu)];
    const decode = (value: string) => value.startsWith('"') ? JSON.parse(value) as string : value;
    const membersOf = (record: RegExpMatchArray) => [...record[3]!.matchAll(/"(?:\\.|[^"\\])*"|[^\s,]+/gu)].map(match => decode(match[0])).sort();
    const groupIds: string[] = [];
    for (const [name, members] of groups) {
      const record = records.find(match => decode(match[2]!) === name);
      assert(record, `missing group ${name} in native text`);
      groupIds.push(decode(record[1]!));
      const ids = members.map(member => {
        const instance = instances.find(entry => entry.label === member);
        assert(instance, `missing ${member}`);
        return instance.id;
      });
      assert.deepEqual(membersOf(record), ids.sort(), `${name}: group members`);
    }
    if (!root) return undefined;
    const outer = records.find(record => decode(record[2]!) === root.name);
    assert(outer, `missing outer group ${root.name}`);
    const localIds = root.local.map(name => {
      const instance = instances.find(entry => entry.label === name);
      assert(instance, `missing local object ${name}`);
      return instance.id;
    });
    assert.deepEqual(membersOf(outer), [...localIds, ...groupIds].sort(), `${root.name}: outer group hierarchy`);
    return decode(outer[1]!);
  };
  const exportFile = async (seat: Seat, id: string, format: "text" | "archive") => {
    const waiting = seat.page.waitForEvent("download", { timeout: 90_000 });
    void waiting.catch(() => undefined);
    const download = await kit.timed(seat, "export " + id + " " + format, () => format === "text" ? kit.command(seat, "exportMesh", { format: "txt" }) : action(seat, "export"), () => waiting);
    const suffix = format === "text" ? ".txt" : ".semio-archive";
    assert(download.suggestedFilename().endsWith(suffix));
    const name = id + suffix;
    const path = join(seat.out, name);
    await download.saveAs(path);
    const bytes = Buffer.from(await Bun.file(path).arrayBuffer());
    assert(bytes.length > 0);
    if (format === "text") assert.match(bytes.toString("utf8"), /^semio lowpoly\.lowpoly\.dsl v1\r?\n/u);
    return { name, bytes };
  };
  const renderedScene = (seat: Seat, count: number) => kit.until("loaded scene of " + count + " meshes", async () => {
    const topology = await kit.sceneTopology(seat);
    if (!topology || topology.instances.length !== count) return false;
    const ready = new Set(topology.meshes.filter(mesh => mesh.indexCount > 0).map(mesh => mesh.id));
    if (!topology.instances.every(instance => instance.meshId && ready.has(instance.meshId))) return false;
    const state = await kit.scene(seat);
    return state.instances.length === count && state.instances.every(instance => {
      const mesh = state.meshes.get(instance.meshId);
      return !!(mesh?.positions.length && mesh.indices.length);
    }) && state;
  }, 90_000);
  const restore = async (seat: Seat, format: "text" | "archive", count: number, file: { name: string; bytes: Buffer }) => {
    await open(seat, "house", 5);
    const house = await snapshot(seat);
    const documents = seat.page.locator("[data-semio-documents]");
    const active = documents.locator('[data-document-open][aria-current="true"]');
    const recent = async () => {
      await seat.page.locator(kit.MODEL).first().focus();
      await seat.page.keyboard.press("ControlOrMeta+o");
      await documents.waitFor({ timeout: 20_000 });
    };
    let houseDocument: string | null = null;
    if (format === "archive") {
      await seat.page.locator(kit.MODEL).first().focus();
      await seat.page.keyboard.press("ControlOrMeta+s");
      await recent();
      houseDocument = await active.getAttribute("data-document-open", { timeout: 30_000 });
      assert(houseDocument, "the House document has an active identity");
      await seat.page.keyboard.press("Escape");
    }
    seat.picker = file;
    if (format === "text") {
      assert.equal(await kit.matrix.clickCommandRow(seat.page, "loadMeshRequest"), "ok");
      await kit.matrix.fillStagedArgument(seat.page, "mode", "replace", "");
      assert.equal(await kit.matrix.submitStagedVerb(seat.page, "loadMeshRequest"), "ok");
    } else await action(seat, "import");
    let state = await renderedScene(seat, count);
    assert.equal(seat.picker, null);
    await kit.rendered(seat);
    if (format === "text" && count === 81) {
      const restored = await snapshot(seat);
      await kit.closePanels(seat);
      await seat.page.locator(kit.MODEL).first().focus();
      await seat.page.keyboard.press("ControlOrMeta+z");
      await renderedScene(seat, 5);
      assert.deepEqual(await snapshot(seat), house, "one undo restores the House before native text import");
      await seat.page.locator(kit.MODEL).first().focus();
      await seat.page.keyboard.press("ControlOrMeta+Shift+z");
      state = await renderedScene(seat, count);
      assert.deepEqual(await snapshot(seat), restored, "one redo restores the full native text import");
    }
    if (format === "archive") {
      const restored = await snapshot(seat);
      await recent();
      const archiveDocument = await active.getAttribute("data-document-open", { timeout: 10_000 });
      assert(archiveDocument && archiveDocument !== houseDocument, "archive import opens a distinct active document");
      const rows = documents.locator("[data-document-open]");
      let ids = await rows.evaluateAll(elements => elements.map(element => element.getAttribute("data-document-open")));
      const old = ids.indexOf(houseDocument);
      assert(old >= 0, "the prior House document remains available");
      await rows.nth(old).click();
      await renderedScene(seat, 5);
      assert.deepEqual(await snapshot(seat), house, "the prior House document is unchanged");
      await recent();
      ids = await rows.evaluateAll(elements => elements.map(element => element.getAttribute("data-document-open")));
      const reopened = ids.indexOf(archiveDocument);
      assert(reopened >= 0, "the imported archive remains available");
      await rows.nth(reopened).click();
      state = await renderedScene(seat, count);
      assert.deepEqual(await snapshot(seat), restored, "reopening the imported archive preserves its geometry and paint");
    }
    return state.instances as Named[];
  };
  const journey = (id: string, count: number, format: "gallery" | "text" | "archive"): Journey => async seat => {
    await kit.boot(seat);
    const wanted = await open(seat, id, count);
    const before = await snapshot(seat);
    if (format !== "gallery") {
      const file = await exportFile(seat, id, format);
      if (format === "text") verifyGroups(file.bytes.toString("utf8"), wanted.groups, (await kit.scene(seat)).instances as Named[]);
      const instances = await restore(seat, format, count, file);
      assert.deepEqual(await snapshot(seat), before, id + ": " + format + " round-trip");
      const reopened = await exportFile(seat, id + "-reopened", "text");
      verifyGroups(reopened.bytes.toString("utf8"), wanted.groups, instances);
    }
    await kit.shot(seat, "gallery-" + id + "-" + format);
  };
  const combine = (format: "text" | "archive"): Journey => async seat => {
    await kit.boot(seat);
    const market = await open(seat, "market-square", 43);
    const marketGeometry = await snapshot(seat);
    const pavilion = await open(seat, "forest-pavilion", 38);
    const pavilionGeometry = await snapshot(seat);
    const pavilionIds = new Set((await kit.scene(seat)).instances.map(instance => instance.id));
    const { label } = await import(join(kit.root, examples, directories["market-square"]!, "\u{1f7e6}\uFE0F.ts"));
    await kit.press(seat, '[data-slot="panel-tab-button"][id="framework.panel.catalogue"], [id="framework.panel.catalogue"]');
    const row = '[data-ui-node-key="lowpoly-play-catalogue.example.market-square"], [id$="/lowpoly-play-catalogue.example.market-square"]';
    await kit.until("Market Square catalogue row", async () => (await seat.page.locator(row).count()) > 0);
    assert((await seat.page.locator(row).first().innerText()).includes(label[seat.lang]));
    const composed = await kit.timed(seat, "combine two composed components", () => kit.press(seat, row), () => renderedScene(seat, 81));
    const all = await snapshot(seat);
    const compareLabels = (a: { label: string }, b: { label: string }) => a.label.localeCompare(b.label);
    assert.deepEqual(all, [...pavilionGeometry, ...marketGeometry].sort(compareLabels));
    const idsOf = (instances: Instance[]) => instances.map(instance => instance.id).sort();
    const composedIds = idsOf(composed.instances);
    assert.equal(new Set(composedIds).size, composedIds.length);
    await kit.closePanels(seat);
    const exportName = "composed-components";
    const file = await exportFile(seat, exportName, format);
    const hierarchy = async (text: string, instances: Named[]) => {
      verifyGroups(text, pavilion.groups, instances);
      return verifyGroups(text, market.groups, instances, { name: label.en, local: (await load("market-square")).objects.map(object => object.name) });
    };
    if (format === "text") {
      const group = await hierarchy(file.bytes.toString("utf8"), composed.instances as Named[]);
      assert(group, "the second component remains a nested group");
      await kit.press(seat, '[data-slot="panel-tab-button"][id="framework.panel.artifact"]');
      const groupRow = '[data-slot="tree-item-row"][data-ui-node-key="lowpoly-document.' + group + '"]';
      await kit.press(seat, groupRow);
      const marketIds = composedIds.filter(id => !pavilionIds.has(id));
      await kit.until("all 43 market members selected", async () => {
        const ids = (await kit.selection(seat)).selectedIds;
        return ids.length === marketIds.length && marketIds.every(id => ids.includes(id));
      });
      await kit.closePanels(seat);
      await seat.page.locator(kit.MODEL).first().focus();
      await seat.page.keyboard.press("ControlOrMeta+d");
      const duplicated = await renderedScene(seat, 124);
      assert.equal(new Set(idsOf(duplicated.instances)).size, 124);
      assert(composedIds.every(id => duplicated.instances.some(instance => instance.id === id)));
      await seat.page.keyboard.press("ControlOrMeta+z");
      const restored = await renderedScene(seat, 81);
      assert.deepEqual(idsOf(restored.instances), composedIds);
      assert.deepEqual(await snapshot(seat), all);
    }
    const reopened = await restore(seat, format, 81, file);
    assert.deepEqual(await snapshot(seat), all, "composed components preserve the full scene");
    const nativeText = await exportFile(seat, exportName + "-reopened", "text");
    assert(await hierarchy(nativeText.bytes.toString("utf8"), reopened), "reopening preserves nested component groups");
    await kit.shot(seat, "catalogue-combine-" + format);
  };
  const insert = (id: string, count: number): Journey => async seat => {
    await kit.boot(seat);
    const wanted = await open(seat, id, count);
    const source = await snapshot(seat);
    await open(seat, "tree", 4);
    const baseline = await snapshot(seat);
    const prior = (await kit.scene(seat)).instances as Named[];
    const priorIds = new Set(prior.map(entry => entry.id));
    await kit.press(seat, '[data-slot="panel-tab-button"][id="framework.panel.catalogue"], [id="framework.panel.catalogue"]');
    const row = `[data-ui-node-key="lowpoly-play-catalogue.example.${id}"], [id$="/lowpoly-play-catalogue.example.${id}"]`;
    const { label } = await import(join(kit.root, examples, directories[id]!, "🟦️.ts"));
    await kit.until(`catalogue ${id}`, async () => (await seat.page.locator(row).count()) > 0);
    assert((await seat.page.locator(row).first().innerText()).includes(label[seat.lang]));
    await kit.timed(seat, `insert ${id}`, () => kit.press(seat, row), () => kit.until(`inserted ${id}`, async () => (await kit.scene(seat)).instances.length === count + prior.length));
    const state = await kit.scene(seat);
    const added = (state.instances as Named[]).filter(entry => !priorIds.has(entry.id));
    assert.equal(added.length, count);
    assert.equal(new Set(added.map(entry => entry.id)).size, count);
    const all = await snapshot(seat);
    assert.deepEqual(all.filter(entry => wanted.names.includes(entry.label)), source, `${id}: inserted geometry, transforms and paint`);
    assert.deepEqual(all.filter(entry => baseline.some(original => original.label === entry.label)), baseline, "existing objects survive insertion");
    await kit.closePanels(seat);
    await kit.until("inserted meshes drawn", async () => {
      const drawn = JSON.parse((await seat.page.locator(`${kit.MODEL} canvas`).first().getAttribute("data-world-geometry-drawn-ids")) ?? "[]") as string[];
      return added.every(entry => drawn.some(id => id.includes(entry.id) || id.includes(entry.meshId)));
    });
    const waiting = seat.page.waitForEvent("download", { timeout: 90_000 });
    void waiting.catch(() => undefined);
    const download = await kit.timed(seat, `export inserted ${id}`, () => kit.command(seat, "exportMesh", { format: "txt" }), () => waiting);
    const path = join(seat.out, `inserted-${id}.txt`);
    await download.saveAs(path);
    const root = verifyGroups(await Bun.file(path).text(), wanted.groups, added, { name: label.en, local: (await load(id)).objects.map(object => object.name) });
    assert(root);
    await kit.press(seat, '[data-slot="panel-tab-button"][id="framework.panel.artifact"], [id="framework.panel.artifact"]');
    const groupRow = `[data-slot="tree-item-row"][data-ui-node-key="lowpoly-document.${root}"]`;
    await kit.until(`outer group ${label.en}`, async () => (await seat.page.locator(groupRow).count()) > 0);
    await seat.page.locator(groupRow).first().click();
    await kit.until("the outer group selects every inserted object", async () => {
      const selected = (await kit.selection(seat)).selectedIds;
      return selected.length === count && added.every(entry => selected.includes(entry.id));
    });
    await kit.closePanels(seat);
    await seat.page.locator(kit.MODEL).first().focus();
    await seat.page.keyboard.press("0");
    const line = seat.page.locator('[data-slot="window"][data-active="true"] [data-slot="search"] [data-slot="input"]').first();
    await kit.until("the typed transform line", async () => await line.inputValue() === "0");
    await line.fill("move x 0.5");
    await line.press("Enter");
    await kit.until("all group members move together", async () => {
      const next = await kit.scene(seat);
      return added.every(entry => {
        const moved = next.instances.find(value => value.id === entry.id);
        return moved && Math.abs(moved.position[0] - entry.position[0] - 0.5) < 1e-3 && Math.abs(moved.position[1] - entry.position[1]) < 1e-3 && Math.abs(moved.position[2] - entry.position[2]) < 1e-3;
      });
    });
    const moved = await snapshot(seat);
    assert.deepEqual(moved.filter(entry => baseline.some(original => original.label === entry.label)), baseline, "moving the group preserves existing objects");
    await seat.page.locator(kit.MODEL).first().focus();
    await seat.page.keyboard.press("ControlOrMeta+z");
    await kit.until("undo group movement", async () => JSON.stringify(await snapshot(seat)) === JSON.stringify(all));
    await seat.page.locator(kit.MODEL).first().focus();
    await seat.page.keyboard.press("ControlOrMeta+z");
    await kit.until(`undo inserted ${id}`, async () => (await kit.scene(seat)).instances.length === prior.length);
    assert.deepEqual(await snapshot(seat), baseline);
    assert.deepEqual((await kit.scene(seat)).instances.map(entry => entry.id).sort(), [...priorIds].sort());
    await seat.page.locator(kit.MODEL).first().focus();
    await seat.page.keyboard.press("ControlOrMeta+Shift+z");
    await kit.until(`redo inserted ${id}`, async () => (await kit.scene(seat)).instances.length === count + prior.length);
    assert.deepEqual(await snapshot(seat), all);
    assert.deepEqual((await kit.scene(seat)).instances.map(entry => entry.id).sort(), state.instances.map(entry => entry.id).sort());
    await seat.page.locator(kit.MODEL).first().focus();
    await seat.page.keyboard.press("ControlOrMeta+Shift+z");
    await kit.until("redo group movement", async () => JSON.stringify(await snapshot(seat)) === JSON.stringify(moved));
    if (id === "house") {
      await kit.press(seat, '[data-slot="panel-tab-button"][id="framework.panel.artifact"]');
      await seat.page.locator(groupRow).first().click();
      await kit.until("House group selection for duplication", async () => {
        const selected = (await kit.selection(seat)).selectedIds;
        return selected.length === count && added.every(entry => selected.includes(entry.id));
      });
      await kit.closePanels(seat);
      const beforeDuplicate = await kit.scene(seat);
      const oldIds = new Set(beforeDuplicate.instances.map(entry => entry.id));
      await seat.page.locator(kit.MODEL).first().focus();
      await seat.page.keyboard.press("ControlOrMeta+d");
      const duplicated = await kit.until("duplicate the selected House group", async () => {
        const next = await kit.scene(seat);
        return next.instances.length === beforeDuplicate.instances.length + count
          && next.instances.every(instance => next.meshes.has(instance.meshId)) && next;
      });
      const copies = duplicated.instances.filter(entry => !oldIds.has(entry.id));
      assert.equal(copies.length, count);
      for (const entry of added) {
        const held = beforeDuplicate.instances.find(object => object.id === entry.id)!;
        const copy = copies.find(object =>
          Math.abs(object.position[0] - held.position[0] - 1) < 1e-3
          && Math.abs(object.position[1] - held.position[1]) < 1e-3
          && Math.abs(object.position[2] - held.position[2]) < 1e-3);
        assert(copy, `duplicated House member ${entry.id} moved by one unit`);
        assert.deepEqual(duplicated.meshes.get(copy.meshId)?.positions, beforeDuplicate.meshes.get(held.meshId)?.positions);
      }
      await seat.page.keyboard.press("ControlOrMeta+z");
      await kit.until("undo duplication in one step", async () => JSON.stringify(await snapshot(seat)) === JSON.stringify(moved));
    }
    await kit.shot(seat, `catalogue-insert-${id}`);
  };
  const touchGallery = async (seat: Seat) => {
    const id = "forest-pavilion", count = 38;
    const wanted = await open(seat, id, count, true);
    const source = await snapshot(seat);
    await open(seat, "tree", 4, true);
    const baseline = await snapshot(seat);
    const prior = (await kit.scene(seat)).instances as Named[];
    const priorIds = new Set(prior.map(entry => entry.id));
    const catalogue = seat.page.locator('[data-slot="panel-tab-button"][id="framework.panel.catalogue"], [id="framework.panel.catalogue"]').first();
    await catalogue.tap();
    const row = seat.page.locator('[data-ui-node-key="lowpoly-play-catalogue.example.forest-pavilion"], [id$="/lowpoly-play-catalogue.example.forest-pavilion"]').first();
    await row.scrollIntoViewIfNeeded();
    const { label } = await import(join(kit.root, examples, directories[id]!, "🟦️.ts"));
    assert((await row.innerText()).includes(label[seat.lang]), "localized Forest Pavilion catalogue row");
    await kit.timed(seat, "touch insert " + id, () => row.tap(), () => renderedScene(seat, count + prior.length));
    const state = await kit.scene(seat);
    const added = (state.instances as Named[]).filter(entry => !priorIds.has(entry.id));
    assert.equal(added.length, count, "independent inserted members");
    assert.equal(new Set(added.map(entry => entry.id)).size, count);
    const all = await snapshot(seat);
    assert.deepEqual(all.filter(entry => wanted.names.includes(entry.label)), source, "touch insertion preserves geometry, transforms and paint");
    assert.deepEqual(all.filter(entry => baseline.some(original => original.label === entry.label)), baseline, "touch insertion preserves the original scene");
    await kit.closePanels(seat);
    const exported = await exportFile(seat, "touch-inserted-" + id, "text");
    const root = verifyGroups(exported.bytes.toString("utf8"), wanted.groups, added, { name: label.en, local: (await load(id)).objects.map(object => object.name) });
    assert(root, "inserted example has one outer group");
    await seat.page.locator('[data-slot="panel-tab-button"][id="framework.panel.artifact"], [id="framework.panel.artifact"]').first().tap();
    const group = seat.page.locator('[data-slot="tree-item-row"][data-ui-node-key="lowpoly-document.' + root + '"]').first();
    await group.scrollIntoViewIfNeeded();
    await group.tap();
    await kit.until("touch selects every reusable group member", async () => {
      const selected = (await kit.selection(seat)).selectedIds;
      return selected.length === count && added.every(entry => selected.includes(entry.id));
    });
    const dimensions = await seat.page.evaluate(() => ({ width: window.innerWidth, scroll: document.documentElement.scrollWidth }));
    assert(dimensions.scroll <= dimensions.width + 1, "the open hierarchy overflows the device viewport");
    await kit.shot(seat, "touch-catalogue-" + id);
  };

  const renderCatalogue: Journey = async seat => {
    await kit.boot(seat);
    for (const [id, count] of [["forest-pavilion", 38], ["market-square", 43]] as const) {
      const current = await kit.settled(seat);
      const option = await galleryOption(seat, id);
      const { names } = await expected(id);
      const ids = [...names].sort();
      const model = seat.page.locator(kit.MODEL).first();
      let started = 0;
      await kit.timed(seat, "draw " + id, () => {
        started = performance.now();
        return option.click();
      }, async () => {
        const roster = await kit.until("the " + id + " instance roster", async () => {
          const values = JSON.parse((await model.getAttribute("data-instances-json")) ?? "[]") as Named[];
          return values.length === count && values.map(instance => instance.label).sort().every((name, index) => name === ids[index]) && values;
        }, 60_000);
        assert.equal(roster.length, ids.length, id + " published instance count");
        seat.latencies.push({ name: "publish roster " + id, ms: Math.round(performance.now() - started) });
        await kit.repainted(seat, current, 500);
        await kit.rendered(seat);
        seat.latencies.push({ name: "observe changed frame " + id, ms: Math.round(performance.now() - started) });
        const stable = await kit.settled(seat);
        assert((await kit.pixels(seat, stable)).content >= 500, id + " retains a drawn model");
      });
      await kit.shot(seat, "drawn-" + id);
    }
  };

  return { touchGallery, journeys: {
    "gallery-catalogue-rendered": renderCatalogue,
    "catalogue-combine-text": combine("text"),
    "catalogue-combine-archive": combine("archive"),
    ...Object.fromEntries(([['forest-pavilion', 38], ['market-square', 43]] as const).flatMap(([id, count]) =>
      (['gallery', 'text', 'archive'] as const).map(format => [`gallery-${id}-${format}`, journey(id, count, format)]))),
    ...Object.fromEntries(([['forest-pavilion', 38], ['market-square', 43], ['house', 5]] as const).map(([id, count]) => [`catalogue-insert-${id}`, insert(id, count)])),
  } };
}

export const touchGallery = (kit: Kit, seat: Seat) => createGalleryChecks(kit).touchGallery(seat);
export default (kit: Kit): Record<string, Journey> => createGalleryChecks(kit).journeys;
