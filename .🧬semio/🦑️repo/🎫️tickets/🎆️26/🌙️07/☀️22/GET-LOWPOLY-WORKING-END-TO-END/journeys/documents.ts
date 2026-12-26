/** 🆕️ Exercises the editor's project lifecycle using the shared shell's keyboard shortcuts. */
import assert from "node:assert/strict";
import type { Journey, Kit } from "../lowpoly-journeys.ts";

export default function documentJourneys(kit: Kit): Record<string, Journey> {
  const { boot, scene, triangleCount, until, MODEL } = kit;

  return {
    "document-new-save-reopen": async seat => {
      const { page } = seat;
      const model = page.locator(MODEL).first();
      const documents = page.locator("[data-semio-documents]");
      const openRows = documents.locator("[data-document-open]");
      const activeRow = documents.locator('[data-document-open][aria-current="true"]');
      const openRecent = async () => {
        await page.keyboard.press("ControlOrMeta+o");
        await documents.waitFor({ timeout: 20_000 });
      };
      const currentGeometry = async () => {
        const snapshot = await scene(seat);
        return [snapshot.instances.length, triangleCount(snapshot)].join(":");
      };

      await boot(seat);
      const originalGeometry = await currentGeometry();
      await model.focus();
      await page.keyboard.press("Alt+n");
      await page.locator('[id$="lowpoly.empty.hint"], [data-ui-node-key="lowpoly.empty.hint"]').first().waitFor({ timeout: 40_000 });
      assert.equal(await model.locator("canvas").count(), 0, "New opens the empty project view");
      await page.locator('[id$="lowpoly.empty.addPrimitive"], [data-ui-node-key="lowpoly.empty.addPrimitive"]').first().click();
      await until("the new document's first object", async () => (await scene(seat)).instances.length === 1, 20_000);
      const newGeometry = await currentGeometry();
      assert.notEqual(newGeometry, originalGeometry);

      await model.focus();
      await page.keyboard.press("ControlOrMeta+s");
      await openRecent();
      await until("both kept documents", async () => (await openRows.count()) === 2, 20_000);
      const currentId = await activeRow.getAttribute("data-document-open", { timeout: 10_000 });
      assert(currentId, "the newer document is marked current");
      const identifiers = await openRows.evaluateAll(rows => rows.map(row => row.getAttribute("data-document-open")));
      const originalId = identifiers.find(id => id && id !== currentId);
      assert(originalId, "the previous document is still kept");
      await openRows.nth(identifiers.indexOf(originalId)).click();
      await until("the previous document", async () => (await currentGeometry()) === originalGeometry, 40_000);

      await openRecent();
      const reopened = await openRows.evaluateAll(rows => rows.map(row => row.getAttribute("data-document-open")));
      const index = reopened.indexOf(currentId);
      assert(index >= 0);
      await openRows.nth(index).click();
      await until("the saved model", async () => (await currentGeometry()) === newGeometry, 40_000);
    },
  };
}
