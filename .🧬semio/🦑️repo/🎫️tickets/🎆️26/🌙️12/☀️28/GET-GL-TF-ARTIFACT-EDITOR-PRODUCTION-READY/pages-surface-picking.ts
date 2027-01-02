import assert from "node:assert/strict";
import { NodeIO } from "@gltf-transform/core";
import type { FileChooser, Page, Worker } from "playwright";
import fixture from "./surface-hover-scenes.json" with { type: "json" };
import { surfaceHoverScene, surfacePickNodeName } from "./surface-hover-scenes.ts";

const world = ".semio-world-3d-host";
const guestSelection = "data-guest-selection-json";

type FrameSample = { elapsedMs: number; browser: { frames: number; longestFrameGapMs: number } };

export async function verifyPackedSurfacePicks(page: Page, chooseFile: () => Promise<FileChooser>, waitForMeshes: (count: number) => Promise<void>, measure: (work: () => Promise<void>) => Promise<FrameSample>) {
  const toolbar = page.getByRole("group", { name: "Animation and cameras", exact: true }).first();
  const camera = toolbar.getByRole("combobox", { name: "Camera", exact: true });
  const canvas = page.locator(`${world} canvas`).first();
  const viewportCenter = async () => {
    await canvas.waitFor({ state: "visible", timeout: 20_000 });
    const bounds = await canvas.boundingBox({ timeout: 20_000 });
    assert.ok(bounds, "Expected a visible world canvas");
    return [bounds.x + bounds.width / 2, bounds.y + bounds.height / 2] as const;
  };
  const treeRow = (name: string) => page.getByRole("treeitem").filter({ has: page.getByText(name, { exact: true }) }).last();
  const requireSelection = (id: string) => page.waitForFunction(({ world, guestSelection, id }) => {
    const row = document.querySelector(world)?.getAttribute(guestSelection);
    const ids = (JSON.parse(row ?? "{}").selectedIds ?? []) as string[];
    return ids.length === 1 && ids[0] === id;
  }, { world, guestSelection, id }, { timeout: 20_000 });

  let surfaceWorkerStarts = 0;
  const observeWorker = (worker: Worker) => {
    const path = decodeURIComponent(new URL(worker.url()).pathname);
    if (/\/🧵️surface-pick-worker(?:-[\w-]+)?\.js$/.test(path)) surfaceWorkerStarts++;
  };
  page.on("worker", observeWorker);
  try {
    const results: Array<{ scene: string; camera: string; selection: string; firstHover: FrameSample; repeatedHover: FrameSample }> = [];
    for (const spec of fixture.scenes) {
      const beforeWorkers = surfaceWorkerStarts;
      const bytes = await surfaceHoverScene(spec);
      const names = [fixture.front.name, fixture.rear.name].map(name => surfacePickNodeName(spec.name, name));
      const gltfDocument = await new NodeIO().readBinary(bytes);
      const nodes = gltfDocument.getRoot().listNodes();
      const ids = names.map(name => {
        const index = nodes.findIndex(node => node.getName() === name);
        assert.ok(index >= 0);
        return `node-${index}`;
      });
      await (await chooseFile()).setFiles({
        name: `${spec.name}.glb`, mimeType: "model/gltf-binary", buffer: Buffer.from(bytes),
      });
      await treeRow(names[0]!).waitFor({ timeout: 45_000 });
      await waitForMeshes(2);
      if (spec.morph) await toolbar.getByRole("button", { name: "Play (Space)", exact: true }).waitFor({ timeout: 20_000 });
      for (const view of fixture.views) {
        const index = [fixture.front.name, fixture.rear.name].indexOf(view.hits[0]!);
        assert.ok(index >= 0);
        const id = ids[index]!;
        await treeRow(names[1 - index]!).click({ timeout: 20_000 });
        await requireSelection(ids[1 - index]!);
        await camera.click({ timeout: 20_000 });
        await page.getByRole("option", { name: view.name, exact: true }).click({ timeout: 20_000 });
        const hoverAttribute = "data-selection-json";
        const requireHover = (expected: string | null) => page.waitForFunction(({ world, hoverAttribute, expected }) => {
          const value = document.querySelector(world)?.getAttribute(hoverAttribute);
          return (JSON.parse(value ?? "{}").hoverTarget?.id ?? null) === expected;
        }, { world, hoverAttribute, expected }, { timeout: 20_000 });
        const hover = async () => {
          const observation = await page.locator(world).first().evaluateHandle((element, attribute) => {
            const seen = new Set<string>();
            const read = (value: string | null) => {
              const hovered = JSON.parse(value ?? "{}").hoverTarget?.id;
              if (typeof hovered === "string") seen.add(hovered);
            };
            const record = (records: MutationRecord[]) => {
              for (const change of records) read(change.oldValue);
              read(element.getAttribute(attribute));
            };
            const observer = new MutationObserver(record);
            observer.observe(element, { attributeFilter: [attribute], attributeOldValue: true });
            return { finish() {
              record(observer.takeRecords());
              observer.disconnect();
              return [...seen];
            }, cancel() { observer.disconnect(); } };
          }, hoverAttribute);
          try {
            const sample = await measure(async () => {
              await page.mouse.move(...await viewportCenter());
              await requireHover(id);
            });
            assert.deepEqual(await observation.evaluate(value => value.finish()), [id], `${spec.name} ${view.name} hover target history`);
            return sample;
          } finally {
            await observation.evaluate(value => value.cancel());
            await observation.dispose();
          }
        };
        await camera.hover({ timeout: 20_000 });
        await requireHover(null);
        const firstHover = await hover();
        await camera.hover({ timeout: 20_000 });
        await requireHover(null);
        const repeatedHover = await hover();
        await page.mouse.click(...await viewportCenter());
        await requireSelection(id);
        results.push({ scene: spec.name, camera: view.name, selection: id, firstHover, repeatedHover });
      }
      assert.equal(surfaceWorkerStarts > beforeWorkers, spec.surfaceWorker, `${spec.name} surface worker activation`);
    }
    return { picks: results, surfaceWorkerStarts };
  } finally {
    page.off("worker", observeWorker);
  }
}
