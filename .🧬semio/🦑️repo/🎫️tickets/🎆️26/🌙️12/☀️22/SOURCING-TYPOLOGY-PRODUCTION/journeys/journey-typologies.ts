import "./setup.ts";
import { assert, runJourneys, type Browser } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { byId, moduleLabel, stock, type Language } from "./demo-stock.ts";
import { errors, evaluate, definitionOf } from "./typology-oracle.ts";
import { close, open } from "./ui.ts";

/** 🌳️ (a) Every one of the ten typologies: its three demo objects are listed and draw geometry; one parameter changes dimensions, mass and picture; a forbidden value shows the engine's message and undo restores; a value outside the field's bounds is refused at the control, in words. English and German.
 * Usage (from the repository root, editor served on 6081): `bun <this file> [en|de ...]`. */

/** 🎚️ Per module: the object, the changed field with its new value and unit, the forbidden value and whether it lies outside the field's bounds, so the control refuses it before the engine sees it. `ipeSize` is a choice, addressed by option id. */
const cases: { id: string; field: string; unit: string; next: string; forbidden: [field: string, value: string]; refused?: true }[] = [
  { id: "wood-beams-gl24h-100x400", field: "length", unit: "m", next: "8.4", forbidden: ["width", "900"], refused: true },
  { id: "wood-columns-glulam-200-200", field: "width", unit: "mm", next: "240", forbidden: ["height", "0.3"] },
  { id: "steel-profiles-ipe-200", field: "ipeSize", unit: "", next: "i240", forbidden: ["length", "99000"], refused: true },
  { id: "wood-slabs-clt-160-5s", field: "length", unit: "m", next: "7.2", forbidden: ["width", "200"] },
  { id: "concrete-slabs-hc-200", field: "length", unit: "m", next: "7.2", forbidden: ["thickness", "40"] },
  { id: "hybrid-slabs-tcc-beam-screws", field: "length", unit: "m", next: "5.4", forbidden: ["concreteThickness", "40"] },
  { id: "wood-walls-frame-exterior-boards", field: "length", unit: "m", next: "4.8", forbidden: ["height", "600"] },
  { id: "concrete-walls-pc-window", field: "length", unit: "m", next: "6", forbidden: ["height", "300"] },
  { id: "windows-casement-timber", field: "width", unit: "mm", next: "1080", forbidden: ["width", "300"] },
  { id: "doors-single-885", field: "width", unit: "mm", next: "1062", forbidden: ["width", "500"] },
];

async function journey(browser: Browser, language: Language) {
  const editor = await open(browser, language);
  const { eventually, step } = editor;
  try {
    await step("the pool lists the three demo objects of each of the ten typologies", async () => {
      const listed = await editor.names(editor.pool());
      const missing = stock.map(row => row[language]).filter(name => !listed.includes(name));
      assert.deepEqual(missing, []);
      assert.equal(new Set(stock.map(row => row.module)).size, 10);
      return { rows: listed.length };
    });
    for (const row of stock) {
      await step(`${row.id}: opens in the preview with geometry`, async () => {
        await editor.select(row.id);
        await eventually(async () => assert.ok(await editor.preview().locator("canvas").count() > 0, "no preview canvas"), 30_000);
        const picture = await editor.picture();
        assert.ok(picture.bytes > 8_000, `the preview looks empty: ${picture.bytes} bytes`);
        return picture;
      });
    }
    for (const entry of cases) {
      const row = byId(entry.id);
      const module = moduleLabel(row.module, language);
      const option = (id: string) => definitionOf(row).fields.find((field: { name: string }) => field.name === entry.field).options.find((candidate: { id: string }) => candidate.id === id).label[language] as string;
      const override = { [entry.field]: entry.unit ? `${entry.next} ${entry.unit}` : `"${entry.next}"` };
      const set = async (field: string, value: string) => {
        if (field === entry.field && !entry.unit) { await editor.reveal(`sourcing-field-${field}`); await editor.choose(`sourcing-field-${field}`, option(value)); }
        else await editor.type(`sourcing-field-${field}`, value);
      };
      await step(`${module}: changing ${entry.field} changes dimensions and picture; undo restores`, async () => {
        assert.notDeepEqual(evaluate(row, override).bounds, evaluate(row).bounds, "the oracle expects other bounds");
        await editor.select(row.id);
        const before = { dimensions: await editor.dimensions(row.id), picture: await editor.picture() };
        await set(entry.field, entry.next);
        try {
          await eventually(async () => assert.notEqual(await editor.dimensions(row.id), before.dimensions, "dimensions unchanged"), 30_000);
          const after = { dimensions: await editor.dimensions(row.id), picture: await editor.picture() };
          assert.notEqual(after.picture.hash, before.picture.hash, "picture unchanged");
          await editor.history("ControlOrMeta+z");
          await eventually(async () => assert.equal(await editor.dimensions(row.id), before.dimensions, "undo did not restore"), 30_000);
          await editor.history("ControlOrMeta+Shift+z");
          await eventually(async () => assert.equal(await editor.dimensions(row.id), after.dimensions, "redo did not restore"), 30_000);
          return { before, after };
        } finally {
          await editor.history("ControlOrMeta+z");
        }
      });
      await step(`${module}: the mass is shown and changes`, async () => {
        const reading = async () => editor.node("sourcing-total-mass").innerText();
        await editor.select(row.id);
        const before = await reading();
        await set(entry.field, entry.next);
        await eventually(async () => assert.notEqual(await reading(), before, "mass unchanged"), 30_000);
        const after = await reading();
        await editor.history("ControlOrMeta+z");
        return { before, after, oracle: [evaluate(row).mass, evaluate(row, override).mass] };
      });
      const [field, value] = entry.forbidden;
      if (entry.refused) {
        await step(`${module}: a value outside the field's bounds is refused at the control and changes nothing`, async () => {
          await editor.select(row.id);
          const before = { value: await editor.value(`sourcing-field-${field}`), dimensions: await editor.dimensions(row.id) };
          await set(field, value);
          const input = await editor.control(`sourcing-field-${field}`);
          assert.equal(await input.getAttribute("aria-invalid"), "true", `${value} is not marked invalid`);
          assert.equal(await editor.dimensions(row.id), before.dimensions, "the refused value changed the object");
          await input.press("Escape");
          await eventually(async () => assert.equal(await input.inputValue(), before.value, "Escape did not restore the field"));
          return { field, value, before };
        });
        await step(`${module}: the refusal of a value outside the field's bounds is explained in words`, async () => {
          await editor.select(row.id);
          await set(field, value);
          const input = await editor.control(`sourcing-field-${field}`);
          try {
            const message = (await editor.details().locator('[data-slot="stepper-refusal"]').allInnerTexts()).join(" ").trim();
            assert.ok(message.length > 0, `${value} is only marked invalid; no text says why`);
            return { field, value, message };
          } finally {
            await input.press("Escape");
          }
        });
        continue;
      }
      await step(`${module}: a forbidden value shows the engine's message; undo restores`, async () => {
        const unit = definitionOf(row).fields.find((candidate: { name: string }) => candidate.name === field).unit as string;
        const messages = errors(row, { [field]: `${value} ${unit}` }, language);
        assert.ok(messages.length > 0, "the oracle expects a message");
        await editor.select(row.id);
        const before = await editor.value(`sourcing-field-${field}`);
        await set(field, value);
        await eventually(async () => {
          const shown = await editor.text();
          for (const message of messages) assert.ok(shown.includes(message), `missing "${message}"`);
        }, 30_000);
        await editor.history("ControlOrMeta+z");
        await eventually(async () => assert.equal(await editor.value(`sourcing-field-${field}`), before, "undo did not restore"), 30_000);
        return { field, value, messages };
      });
    }
  } finally {
    await close(editor);
  }
}

await runJourneys("typologies", journey);
