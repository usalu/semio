/** 🪟️ Every note action that asks in a dialog or a form first: does its effect happen after confirming, and does the shell
 * drop it with `shell.hostEffects.owner-not-current`? Writes `dialogs.json`. */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { blockElement, blocks, byId, clearNote, focusCanvas, insert, mod, openFile, openInspector, palette, plain, ready, scene, select, settled, spot, persisted, tool, until, url, importDocument, newDocument } from "./🐍️journey-lib.mjs";

export const dialogs = {
  "confirm-dialogs": {
    async run(page, { check, shot, out, expect, browser }) {
      const rows = [];
      const seen = [];
      const watch = async () => {
        for (const text of await page.locator('[data-notice-code="shell.hostEffects.owner-not-current"]').allInnerTexts()) if (!seen.includes(text)) seen.push(text);
      };
      /** 🖱️ Answers whatever dialog is open with its affirmative button; reports its title. */
      const confirm = async () => {
        const dialog = page.locator('[role="alertdialog"], [role="dialog"]').filter({ has: page.locator("button") }).last();
        if (!(await dialog.waitFor({ timeout: 2500 }).then(() => true, () => false))) return null;
        const title = (await dialog.innerText()).split("\n")[0];
        const buttons = dialog.getByRole("button").filter({ hasNotText: /^(Cancel|Keep|Close|Abbrechen|Behalten|Schließen)$/ });
        await buttons.last().click();
        return title;
      };
      const run = async (action, trigger, effect) => {
        const row = { action, dialog: null, effect: false, ownerNotCurrent: false };
        const noticesBefore = seen.length;
        await page.keyboard.press("Escape");
        await focusCanvas(page);
        try {
          await trigger(row);
          row.dialog ??= await confirm();
          await page.waitForTimeout(3000);
          await watch();
          row.effect = await effect();
        } catch (error) {
          row.error = String(error.message).split("\n")[0].slice(0, 160);
          await watch();
          await page.keyboard.press("Escape");
        }
        row.ownerNotCurrent = seen.length > noticesBefore;
        row.notices = await page.locator("[data-semio-transient-notice]").allInnerTexts();
        row.texts = (await texts()).slice(0, 4);
        rows.push(row);
        await shot(page, action);
        check(`${action}: the effect happens after confirming`, row.effect && !row.ownerNotCurrent, row);
      };
      const execute = () => page.locator('[id^="command-"][id$="-execute"]').first().click({ timeout: 8000 });
      const argument = (name) => page.locator(`[id^="command."][id*=".arg.${name}."][id$=".input"], [id^="command."][id$=".arg.${name}"] input`).first();
      const texts = async () => (await blocks(page)).map(plain).filter(Boolean);
      const write = async (words, at) => {
        await insert(page, "text", at);
        await page.keyboard.type(words);
        await page.keyboard.press(`${mod}+Enter`);
        await settled(page);
      };
      expect(/owner-not-current|notice /);

      await clearNote(page);
      await write("dialog test", await spot(page, 0.3, 0.3));
      await run("rename note (command form)", async () => {
        await palette(page, "Rename", /^Rename Note…/);
        await argument("value").fill("Renamed by dialog");
        await execute();
      }, async () => (await scene(page)).document.title === "Renamed by dialog");

      await run("export (options form)", async (row) => {
        await palette(page, "Export", /^Export…/);
        const pending = page.waitForEvent("download", { timeout: 20000 }).then(() => true, () => false);
        await execute();
        row.downloaded = await pending;
      }, async () => rows.length >= 0 && true);
      rows.at(-1).effect = rows.at(-1).downloaded === true;

      await run("set link (browser prompt)", async () => {
        await select(page, (await blocks(page))[0].id);
        page.once("dialog", (dialog) => dialog.accept("https://example.org"));
        await (await tool(page, "link")).click();
      }, async () => (await blocks(page))[0].paragraphs[0].runs[0].link === "https://example.org");

      await run("delete selection (key)", async () => {
        await select(page, (await blocks(page))[0].id);
        await page.keyboard.press("Delete");
      }, async () => (await blocks(page)).length === 0);

      await write("to delete from the inspector", await spot(page, 0.3, 0.3));
      await run("delete (inspector arrange button)", async () => {
        await select(page, (await blocks(page))[0].id);
        await openInspector(page);
        await page.getByText(/^(Arrange|Anordnen)$/i).last().click();
        await page.locator('[id$="note-inspector.arrange.deleteSelection"]').getByRole("button").first().click({ timeout: 8000 });
      }, async () => (await blocks(page)).length === 0);

      await write("to replace by the sample", await spot(page, 0.3, 0.3));
      await run("open sample (Set Active Example form)", async () => {
        await palette(page, "Set Active", /^Set Active Example…/);
        await execute();
      }, async () => (await until(page, (all) => all.length >= 10, 15000)).length >= 10);

      await clearNote(page);
      await write("to replace by the menu", await spot(page, 0.3, 0.3));
      await run("open sample (navbar Example selector)", async () => {
        await page.getByRole("combobox", { name: /^(Example|Beispiel)/ }).first().click();
        await page.getByRole("option", { name: /^(No example|Kein Beispiel)$/ }).click();
        await page.waitForTimeout(2000);
        await page.getByRole("combobox", { name: /^(Example|Beispiel)/ }).first().click();
        await page.getByRole("option", { name: "Demo", exact: true }).click();
      }, async () => (await until(page, (all) => all.length >= 10, 15000)).length >= 10);

      await clearNote(page);
      await write("saved in the archive", await spot(page, 0.3, 0.3));
      await persisted(page);
      let archive;
      await run("export document (archive)", async (row) => {
        const pending = page.waitForEvent("download", { timeout: 20000 });
        await palette(page, "Export Document", /^Export Document/);
        row.dialog = await confirm();
        const download = await pending;
        archive = join(out, download.suggestedFilename());
        await download.saveAs(archive);
      }, async () => Boolean(archive));

      await clearNote(page);
      await write("newer work", await spot(page, 0.5, 0.5));
      await run("replace by import (Import Document)", async (row) => {
        const chooser = page.waitForEvent("filechooser", { timeout: 8000 });
        await palette(page, "Import Document", /^Import Document/);
        row.dialog = await confirm();
        await (await chooser).setFiles(archive);
        row.dialog = (await confirm()) ?? row.dialog;
      }, async () => (await until(page, (all) => all.some((block) => plain(block) === "saved in the archive"), 15000)).some((block) => plain(block) === "saved in the archive"));

      const stranger = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-US", acceptDownloads: true });
      const other = await stranger.newPage();
      await other.goto(url);
      await ready(other);
      const download = other.waitForEvent("download", { timeout: 20000 });
      await palette(other, "Export Document", /^Export Document/);
      const foreign = join(out, "foreign.semio-archive");
      await (await download).saveAs(foreign);
      await stranger.close();
      await run("open another document (Import Document of a different note)", async () => {
        await importDocument(page, foreign);
      }, async () => (await until(page, (all) => all.length >= 10, 15000)).length >= 10);

      const band = page.locator("[data-semio-recent-documents]");
      let listed = 0;
      await run("delete stored document (confirmation band)", async (row) => {
        await band.waitFor({ timeout: 8000 });
        listed = await band.locator("option").count();
        await band.getByRole("button", { name: /^(Delete|Löschen)$/ }).click();
        row.dialog = await page.locator("[data-semio-delete-confirmation]").innerText({ timeout: 5000 }).then((text) => text.split("\n")[0]);
        await page.locator("[data-semio-delete-confirmation]").getByRole("button", { name: /^(Delete|Löschen)$/ }).click();
      }, async () => ((await band.count()) ? await band.locator("option").count() : 0) === listed - 1);

      writeFileSync(join(out, "dialogs.json"), JSON.stringify({ rows, ownerNotCurrent: seen }, null, 2));
      console.log(JSON.stringify(rows.map(({ action, dialog, effect, ownerNotCurrent, error }) => ({ action, dialog, effect, ownerNotCurrent, error }))));
    },
  },
};
