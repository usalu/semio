import { writeFile } from "node:fs/promises";
import type { DocumentArchivePack } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";
import { assert, boot, cad, join, names, out, runJourneys, session, type Browser, type Page } from "./journey-kit.ts";

/** 🧾️ Captures whether the successor receives a direct archive or attaches the settled shared head. */
async function observeRolePreparation(page: Page, captureArchive: boolean) {
  const suffix = "/🏛️ShellHost/🔀️surface-switch/📄️document/🟦️.ts";
  await page.route(url => !url.searchParams.has("cadRoleProbeOriginal") && decodeURIComponent(url.pathname).endsWith(suffix), async route => {
    const url = new URL(route.request().url());
    url.searchParams.set("cadRoleProbeOriginal", "1");
    const module = JSON.stringify(url.pathname + url.search);
    await route.fulfill({ contentType: "application/javascript", body: `
export * from ${module};
import { prepareDocumentSurfaceV1 as original } from ${module};
export function prepareDocumentSurfaceV1(ports) {
  const trace = (port) => async (...args) => {
    try { return await ports[port](...args); }
    catch (error) { console.info("CAD role preparation fault " + port); throw error; }
  };
  return original({
    ...ports,
    capture: async () => {
      const archive = await trace("capture")();
      if (${captureArchive} && archive !== null) globalThis.__cadEditedRoleArchive ??= archive;
      console.info("CAD role preparation " + (archive === null ? "shared-head" : "direct-archive"));
      return archive;
    },
    create: trace("create"),
    restore: trace("restore"),
    attach: trace("attach"),
    release: trace("release"),
  });
}
` });
  });
}

/** 👁️ CAD viewer journey through the shell's in-place viewer and editor role switch.
 * Usage: `bun cad-journey-viewer.ts [en|de ...]`.
 * @see ./journey-kit.ts */
export async function runCadViewer(browser: Browser, language: "en" | "de", diagnostics = false) {
  const s = await session(browser, language);
  const { page, step, eventually } = s;
  const n = names[language], c = cad(page);
  const captureArchive = diagnostics && process.env.CAD_CAPTURE_ROLE_ARCHIVE === "1";
  const preparationRoutes: string[] = [], preparationFaults: string[] = [];
  const switchFailure = Promise.withResolvers<string>();
  page.on("console", message => {
    if (message.text().startsWith("CAD role preparation fault ")) preparationFaults.push(message.text().slice("CAD role preparation fault ".length));
    else if (message.text().startsWith("CAD role preparation ")) preparationRoutes.push(message.text().slice("CAD role preparation ".length));
    if (!message.text().startsWith("role switch to ")) return;
    const failure = message.args()[1];
    if (!failure) { switchFailure.resolve(message.text()); return; }
    void failure.evaluate(value => {
      const capture = (error: unknown, depth: number): unknown => {
        if (depth === 0 || !error || typeof error !== "object") return String(error).slice(0, 1200);
        const fields = error as Record<string, unknown>;
        return {
          name: fields.name, message: fields.message, code: fields.code, detail: fields.detail,
          fault: fields.fault === undefined ? undefined : capture(fields.fault, depth - 1),
          cause: fields.cause === undefined ? undefined : capture(fields.cause, depth - 1),
          errors: Array.isArray(fields.errors) ? fields.errors.slice(0, 8).map(child => capture(child, depth - 1)) : undefined,
        };
      };
      return capture(value, 5);
    }).then(error => {
      const description = JSON.stringify(error);
      const where = `route ${preparationRoutes.join(", ") || "unknown"}, failed ports ${preparationFaults.join(", ") || "unknown"}`;
      console.error(`${language}: role switch failure (${where}) ${description}`);
      switchFailure.resolve(`${where}. ${description}`);
    }).catch(() => switchFailure.resolve(message.text()));
  });
  const roleButton = (value: string) => page.locator(`[id="playground.navbar.roles.${value}"]`);
  const waitForRole = (role: "viewer" | "editor") => Promise.race([
    eventually(async () => assert.equal(await roleButton(role).getAttribute("aria-pressed"), "true"), 90_000),
    switchFailure.promise.then(description => { throw Error(description); }),
  ]);
  const shape = c.window(n.windows[0]);
  const world = shape.locator("[data-instances-json]").first();
  const search = page.locator('[role="dialog"] [data-slot="command-input"]').first();
  const commandRow = (command: string) => page.locator(`[role="option"][data-command-item-id$=".${command}"]`);
  const objectIds = async () => {
    const objects: { readonly id: string }[] = JSON.parse((await world.getAttribute("data-instances-json", { timeout: 15_000 })) ?? "[]");
    return objects.map(object => object.id).sort();
  };
  const geometry = () => world.evaluate(element => {
    const instances: { id: string; meshId: string; position: number[]; rotation: number[]; scale: number[] }[] = JSON.parse(element.getAttribute("data-instances-json") ?? "[]");
    const meshes: { id: string; url?: string; kind?: string; data?: unknown }[] = JSON.parse(element.getAttribute("data-meshes-json") ?? "[]");
    return {
      instances: instances.map(({ id, meshId, position, rotation, scale }) => ({ id, meshId, position, rotation, scale })).sort((a, b) => a.id.localeCompare(b.id)),
      meshes: meshes.sort((a, b) => a.id.localeCompare(b.id)),
    };
  }, undefined, { timeout: 15_000 });
  try {
    if (diagnostics) await observeRolePreparation(page, captureArchive);
    await boot(s);
    await c.awaitDocumentLoaded();
    await eventually(async () => assert.ok((await objectIds()).length > 0), 30_000);
    await step("viewer displays the edited document with a read-only Shape pane", async () => {
      const before = await objectIds();
      await c.palette(n.addObject, ".addObject");
      await eventually(async () => assert.equal((await objectIds()).length, before.length + 1), 15_000);
      const edited = await objectIds();
      const scene = await geometry();
      const meshesById = new Map(scene.meshes.map(mesh => [mesh.id, mesh]));
      assert.equal(scene.instances.length, edited.length);
      for (const { id, meshId } of scene.instances) {
        const mesh = meshesById.get(meshId);
        assert.ok(mesh?.url || mesh?.kind || mesh?.data, `instance ${id} is missing mesh ${meshId}`);
      }
      await roleButton("viewer").click({ timeout: 15_000 });
      await waitForRole("viewer");
      await shape.locator("canvas").first().waitFor({ state: "visible", timeout: 30_000 });
      await eventually(async () => assert.deepEqual(await objectIds(), edited), 90_000);
      assert.deepEqual(await geometry(), scene);
      for (const name of n.windows.slice(1)) assert.equal(await c.window(name).count(), 0);
      await page.keyboard.press("ControlOrMeta+p");
      await search.fill(n.windows[0], { timeout: 15_000 });
      await page.locator('[role="option"][data-command-item-id="window.cad-view-shape"]').waitFor({ state: "visible", timeout: 15_000 });
      for (const [label, command] of [[n.addObject, "addObject"], [n.duplicate, "duplicateObject"], [n.delete, "deleteObject"]]) {
        await search.fill(label);
        await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
        assert.equal(await commandRow(command).count(), 0, `viewer offers ${command}`);
      }
      await page.keyboard.press("Escape");
      await roleButton("editor").click({ timeout: 15_000 });
      await waitForRole("editor");
      await eventually(async () => assert.deepEqual(await objectIds(), edited), 90_000);
      assert.deepEqual(await geometry(), scene);
      for (const name of n.windows.slice(1)) await c.window(name).waitFor({ state: "visible", timeout: 30_000 });
      await page.keyboard.press("ControlOrMeta+p");
      await search.fill(n.addObject, { timeout: 15_000 });
      await commandRow("addObject").first().waitFor({ state: "visible", timeout: 15_000 });
      await page.keyboard.press("Escape");
      if (diagnostics) assert.equal(preparationRoutes.length, 2, "both role switches must prepare the existing document");
      return { before, edited, meshCount: scene.meshes.length, preparationRoutes };
    });
    if (captureArchive) {
      const archive = await page.evaluate(() => {
        const source = (globalThis as typeof globalThis & { __cadEditedRoleArchive?: DocumentArchivePack }).__cadEditedRoleArchive;
        if (!source) return null;
        return {
          parent_pack: Array.from(source.parent_pack),
          parent_spr: Array.from(source.parent_spr),
          members: source.members.map(member => ({ ...member, envelope_pack: Array.from(member.envelope_pack) })),
        };
      });
      assert.ok(archive, "the edited Demo did not provide a direct archive");
      await writeFile(join(out, `cad-edited-demo-archive-${language}.json`), JSON.stringify(archive));
      console.log(`Captured ${language} edited Demo archive with ${archive.members.length} members`);
    }
  } finally {
    await s.context.close();
  }
}

if (import.meta.main) await runJourneys("cad-journey-viewer", (browser, language) => runCadViewer(browser, language, true));
