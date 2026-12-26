import {example, INSPECTOR, type Scenario} from "../lib.ts";
import {activate, counts, deselect, families, listed, open, redo, undo} from "../model.ts";

/** 🏃️ ENERGY_LONG="zones:30,people:3": cycles of create, undo and redo per family in one session. */
export const scenario: Scenario = {id: "long", title: "One long editing session", async run(context) {
  if (!context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null)) return;
  await context.page.waitForTimeout(5000);
  context.page.on("console", (message: any) => { if (message.type() === "error") console.log("[error]", message.text().slice(0, 1500)); });
  const all = families();
  let edits = 0;
  for (const part of (process.env.ENERGY_LONG ?? "zones:30").split(",")) {
    const [name, cycles = "1"] = part.split(":"), family = all.find(entry => entry.family === name)!;
    for (let cycle = 1; cycle <= Number(cycles); cycle++) {
      const before = (await listed(context, family)).length, began = performance.now();
      await deselect(context);
      await open(context, INSPECTOR, "add");
      let pressed = await activate(context, INSPECTOR, `${INSPECTOR}.add.${name}`);
      if (!pressed) { await context.page.waitForTimeout(1500); await open(context, INSPECTOR, "add"); pressed = await activate(context, INSPECTOR, `${INSPECTOR}.add.${name}`); }
      const created = pressed && await counts(context, family, before + 1);
      if (created) { await undo(context); edits += 2; }
      const undone = created && await counts(context, family, before);
      if (undone) { await redo(context); edits += 1; }
      const redone = undone && await counts(context, family, before + 1);
      if (!context.check(`${name} cycle ${cycle}, ${edits} edits`, redone, `${(performance.now() - began).toFixed(0)} ms created ${!!created} undone ${!!undone} pressed ${pressed}`)) { await context.shot("long"); return; }
    }
  }
}};
