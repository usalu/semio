import assert from "node:assert/strict";
import { mkdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import fixture from "./🔣️block2d-edit-history.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const available = ["block2d", "block3d", "block5d"];
  const selected = process.env.SEMIO_BLOCK_ROLE_VARIANT;
  assert.ok(selected === undefined || available.includes(selected));
  for (const route of selected === undefined ? available : [selected]) {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
    try {
      const page = await context.newPage();
      const errors: string[] = [];
      page.on("pageerror", error => errors.push(error.message));
      page.on("console", event => { if (/role switch to .* failed/u.test(event.text())) errors.push(event.text()); });
      const roleGroup = page.locator('[id="playground.navbar.roles"]');
      const surface = () => page.locator(route === "block2d"
        ? "[data-drawing-surface]:visible"
        : "[data-meshes-json]:visible").first();
      const ready = async () => {
        await surface().locator("canvas").first().waitFor({ timeout: 45_000 });
        await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
      };
      const role = (value: string) => roleGroup.locator(`[data-role="${value}"]`);
      const switchRole = async (value: string) => {
        await role(value).click({ timeout: 12_000 });
        await role(value).and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30_000 });
        await roleGroup.and(page.locator('[aria-busy="true"]')).waitFor({ state: "hidden", timeout: 30_000 });
        await ready();
        assert.ok((await role(value).getAttribute("data-app-id"))?.endsWith(`#${value}`));
      };
      const edited = page.locator(`[role="treeitem"][data-ui-node-key="${fixture.createdRowKey}"]`);
      const meshUrls = async () => {
        const serialized = await surface().getAttribute("data-meshes-json");
        return serialized ? (JSON.parse(serialized) as Array<{ url: string }>).map(mesh => mesh.url).sort() : [];
      };
      const url = new URL(`/${route}/`, origin);
      url.searchParams.set("example", fixture.example);
      assert.ok((await page.goto(url.href))?.ok());
      await ready();
      const waitGeometry = () => page.waitForFunction(() => Array.from(document.querySelectorAll("[data-meshes-json]")).some(element => element.getBoundingClientRect().width > 0 && (element.getAttribute("data-meshes-json") ?? "").includes("forest")));
      if (route !== "block2d") await waitGeometry();
      const before = await meshUrls();
      if (route === "block2d") {
        await surface().focus();
        await page.keyboard.press("ControlOrMeta+P");
        const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
        await dialog.getByRole("combobox").fill("Add Handle Kind");
        await dialog.locator('[data-command-item-id$=".addHandleKind"]').click({ timeout: 10_000 });
        const artifact = page.getByRole("button", { name: /^(Artifact|Document)$/ }).first();
        if (!await edited.count()) await artifact.click({ timeout: 10_000 });
        await edited.waitFor({ timeout: 15_000 });
        await page.locator('[data-semio-browser-documents="saved"]').waitFor({ timeout: 30_000 });
      } else {
        assert.ok(before.some(url => url.endsWith("forest.glb") || url.includes("forest")));
      }
      try {
        const archiveDirectory = process.env.SEMIO_BROWSER_DIAGNOSTICS;
        const capture = process.env.SEMIO_CAPTURE_ROLE_ARCHIVE;
        if (capture && archiveDirectory) {
          await mkdir(archiveDirectory, { recursive: true });
          const backup = capture === "backup";
          if (capture === "catalog") {
            assert.equal(route, "block3d");
            const command = async (label: string, id: string) => {
              await surface().focus();
              await page.keyboard.press("ControlOrMeta+P");
              const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
              await dialog.getByRole("combobox").fill(label);
              const item = dialog.locator(`[data-command-item-id$="${id}"]`);
              await item.waitFor({ timeout: 10_000 });
              return item;
            };
            const exportArchive = async (version: string) => {
              const item = await command("Export", "exportArtifactDocument");
              const result = page.waitForEvent("download", { timeout: 20_000 });
              await item.click();
              const path = join(archiveDirectory, `${route}-editor-${version}.semio`);
              await (await result).saveAs(path);
              const archive = decodeDocumentArchiveBytes(await readFile(path));
              assert.equal(archive.members.length, 1);
              const [catalog] = archive.members;
              assert.equal(catalog.reference.artifact_kind, "s.stdio.semio");
              assert.equal(catalog.reference.subset, "kit");
              assert.equal(catalog.owner.slot, "catalog");
              assert.equal(catalog.owner.child_id, catalog.reference.artifact_id);
              assert.ok(catalog.envelope_pack.length > 0);
              return catalog;
            };
            const initialCatalog = await exportArchive("initial");
            await (await command("Add Vortex Kind", ".addVortexKind")).click();
            const editedCatalog = await exportArchive("edited");
            assert.equal(editedCatalog.owner.parent.artifact_id, initialCatalog.owner.parent.artifact_id);
            assert.notEqual(editedCatalog.reference.artifact_id, initialCatalog.reference.artifact_id);
            console.log("block3d: genuine exports contain the exact owned catalog before and after the edit");
          } else {
            await surface().focus();
            await page.keyboard.press("ControlOrMeta+P");
            const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
            await dialog.getByRole("combobox").fill(backup ? "Add Vortex Kind" : "Export");
            const command = dialog.locator(backup ? '[data-command-item-id$=".addVortexKind"]' : '[data-command-item-id$="exportArtifactDocument"]');
            await command.waitFor({ timeout: 10_000 });
            if (backup) {
              await command.click();
              await page.locator('[data-semio-browser-documents="saved"]').waitFor({ timeout: 30_000 });
            }
            const file = page.waitForEvent("download", { timeout: 20_000 });
            await (backup ? page.locator('[data-semio-browser-document-action="backup"]') : command).click();
            await (await file).saveAs(join(archiveDirectory, `${route}-editor.semio`));
          }
        }
        await switchRole("viewer");
        assert.ok(await role("viewer").getAttribute("aria-description"));
        if (route !== "block2d") {
          await waitGeometry();
          assert.deepEqual(await meshUrls(), before);
        }
        await switchRole("editor");
        if (route === "block2d") {
          if (!await edited.count()) await page.getByRole("button", { name: /^(Artifact|Document)$/ }).first().click({ timeout: 10_000 });
          await edited.waitFor({ timeout: 15_000 });
        } else {
          await waitGeometry();
          assert.deepEqual(await meshUrls(), before);
        }
        assert.deepEqual(errors, []);
        console.log(`${route}: original document survived switching to Viewer and back to Editor`);
      } catch (error) {
        const text = await page.locator("body").innerText({ timeout: 2_000 }).catch(() => "");
        console.error(JSON.stringify({ route, errors, text: text.trim().slice(0, 1800) }));
        throw error;
      }
    } finally { await context.close(); }
  }
} finally { await browser.close(); }
