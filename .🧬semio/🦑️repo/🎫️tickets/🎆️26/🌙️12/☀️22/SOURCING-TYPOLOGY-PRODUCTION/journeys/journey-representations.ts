import "./setup.ts";
import { assert, runJourneys, type Browser } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { byId, type Language } from "./demo-stock.ts";
import { writeMedia } from "./media.ts";
import { close, open } from "./ui.ts";

/** 🧊️ (b) Representations: attach a GLB and a PLY, switch the shown one, add a box sized like the object, scale, turn and move the shown one (the parametric one has no placement), remove, undo and redo, survive a reload. English and German.
 * Usage (from the repository root, editor served on 6081): `bun <this file> [en|de ...]`. */

const media = writeMedia();

async function journey(browser: Browser, language: Language) {
  const editor = await open(browser, language);
  const { eventually, step } = editor;
  const t = language === "en" ? { section: "Representations", activate: "Show", delete: "Delete", active: "shown" } : { section: "Darstellungen", activate: "Anzeigen", delete: "Löschen", active: "angezeigt" };
  const id = byId("wood-beams-gl24h-100x400").id;
  const listed = () => editor.details().locator('[data-ui-node-key^="sourcing-representation-attachment-"]:not([data-ui-node-key$="-name"]):not([data-ui-node-key$="-activate"]):not([data-ui-node-key$="-delete"])').count();
  const show = async () => { await editor.select(id); await editor.section(t.section); };
  try {
    await editor.persist();
    await show();
    const parametric = await editor.picture();
    const parametricShape = await editor.footprint();
    let model = parametric, cloud = parametric, modelShape = parametricShape;
    await step("attaching a GLB adds a representation and shows it", async () => {
      await editor.attach(media.glb);
      await eventually(async () => assert.ok((await editor.text()).includes(`box.glb (${t.active})`), "box.glb is not the shown representation"), 30_000);
      model = await editor.picture();
      assert.notEqual(model.hash, parametric.hash, "the preview did not change");
      modelShape = await editor.footprint();
      assert.ok(modelShape.count > parametricShape.count + 100, `the model draws ${modelShape.count} dark pixels, the parametric shape ${parametricShape.count}`);
      return { model, modelShape };
    });
    await step("attaching a PLY point cloud adds a representation and shows it", async () => {
      await editor.attach(media.ply);
      await eventually(async () => assert.ok((await editor.text()).includes(`cloud.ply (${t.active})`), "cloud.ply is not the shown representation"), 30_000);
      cloud = await editor.picture();
      assert.notEqual(cloud.hash, model.hash, "the preview did not change");
      return { cloud };
    });
    await step("switching the shown representation changes the picture", async () => {
      await editor.details().getByRole("button", { name: `${t.activate}: box.glb`, exact: true }).click();
      await eventually(async () => assert.ok((await editor.text()).includes(`box.glb (${t.active})`)));
      assert.equal((await editor.picture()).hash, model.hash);
      return {};
    });
    await step("the parametric representation has no placement controls, an attached model has them", async () => {
      assert.equal(await editor.node("sourcing-placement-scale").count(), 1, "box.glb offers no scale");
      await editor.press("sourcing-representation-parametric-activate");
      await eventually(async () => assert.equal(await editor.node("sourcing-placement-scale").count(), 0, "the parametric representation can be placed"));
      await editor.details().getByRole("button", { name: `${t.activate}: box.glb`, exact: true }).click();
      return {};
    });
    await step("scale, rotation and position of the shown representation change the picture, back to the origin restores it", async () => {
      const before = await editor.picture();
      const seen = [before.hash];
      for (const [part, next] of [["scale", "1.5"], ["rz", "30"], ["x", "0.5"]] as const) {
        await editor.type(`sourcing-placement-${part}`, next);
        await eventually(async () => assert.ok(!seen.includes((await editor.picture()).hash), `${part} did not change the picture`), 30_000);
        seen.push((await editor.picture()).hash);
      }
      await editor.press("sourcing-placement-reset");
      await eventually(async () => assert.equal((await editor.picture()).hash, before.hash), 30_000);
      return { pictures: seen.length };
    });
    await step("a box sized like the object is added and shown", async () => {
      const sides = [];
      for (const axis of ["width", "depth", "height"] as const) {
        const side = Number((await editor.value(`sourcing-box-${{ width: "x", depth: "y", height: "z" }[axis]}`)).replace(",", "."));
        assert.ok(side > 0, `${axis} is not prefilled`);
        sides.push(side);
      }
      await editor.press("sourcing-attach-box");
      await eventually(async () => assert.ok((await editor.text()).includes(`Box 1 (${t.active})`), "the box is not the shown representation"), 30_000);
      await editor.details().getByRole("button", { name: `${t.activate}: box.glb`, exact: true }).click();
      return { sides };
    });
    await step("removing, undo and redo", async () => {
      const remove = editor.details().getByRole("button", { name: `${t.delete}: cloud.ply`, exact: true });
      await remove.click();
      await eventually(async () => assert.equal(await remove.count(), 0, "cloud.ply still listed"));
      await editor.history("ControlOrMeta+z");
      await eventually(async () => assert.equal(await remove.count(), 1, "undo did not bring it back"));
      await editor.history("ControlOrMeta+Shift+z");
      await eventually(async () => assert.equal(await remove.count(), 0, "redo did not remove it"));
      return { representations: await listed() };
    });
    await step("after a reload the attached model is still shown", async () => {
      await editor.reload();
      await show();
      await eventually(async () => assert.ok((await editor.text()).includes(`box.glb (${t.active})`)), 30_000);
      await editor.choose("sourcing-details-section", 0);
      await eventually(async () => assert.equal(await editor.preview().locator('[id*="framework.operation."][id$=".cancel"]').count(), 0, "the geometry job is still running"), 180_000);
      await editor.picture();
      const again = await editor.footprint();
      assert.ok(again.count > parametricShape.count + 100, `the model is not drawn after the reload: ${again.count} dark pixels`);
      assert.ok(Math.abs(again.count - modelShape.count) <= modelShape.count / 10, `the model changed its size: ${modelShape.count} to ${again.count} dark pixels`);
      for (const side of ["left", "right", "top", "bottom"] as const) assert.ok(Math.abs(again[side] - modelShape[side]) <= 3, `the model moved at its ${side} edge: ${modelShape[side]} to ${again[side]}`);
      return { modelShape, again };
    });
  } finally {
    await close(editor);
  }
}

await runJourneys("representations", journey);
