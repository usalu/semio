/** 🎛️ Shared command-panel driver of the Draw journeys: ids as the served footer Command panel really names them (verified by `discoverCommandForms`, 2026-11-29, 60231).
 *  Row:     command.app.draw.s.draw.drawing@1/*#editor.<id>            (inside the category tab, `command.category.<category>`)
 *  Args:    command.app.draw.s.draw.drawing@1/*#editor.<id>.arg.<arg>.input   (`.label`, role combobox for choices)
 *  Controls command-app.draw.s.draw.drawing@1/*#editor.<id>-execute and -reset   (hyphen, not `.execute`)
 *  Categories: document = setActiveExample deleteSelection editFill editPath editSelection combineBoolean addLayer; transfer = importArtifactDocument exportArtifactDocument importSvg exportDocument.
 *  The category tab is a TOGGLE (a click on the selected one collapses it, no rows) and the opened command's row is replaced by its form, so the driver clicks the tab only when `aria-selected` is not "true" and reuses an already open form (verified 2026-11-29, 50928).
 *  History verbs are not commands: use the keyboard. */
export const COMMAND_PREFIX = "app.draw.s.draw.drawing@1/*#editor.";
export const COMMAND_CATEGORY = { setActiveExample: "document", deleteSelection: "document", editFill: "document", editPath: "document", editSelection: "document", combineBoolean: "document", addLayer: "document", importArtifactDocument: "transfer", exportArtifactDocument: "transfer", importSvg: "transfer", exportDocument: "transfer" };
export const commandRowId = id => `command.${COMMAND_PREFIX}${id}`;
export const commandArgId = (id, arg, part = "input") => `command.${COMMAND_PREFIX}${id}.arg.${arg}.${part}`;
export const commandExecuteId = id => `command-${COMMAND_PREFIX}${id}-execute`;
export const commandResetId = id => `command-${COMMAND_PREFIX}${id}-reset`;
/** Commands with no arguments have no form: their row is the control (`execute` of the returned form is the row, `direct: true`). Verified 2026-11-29: deleteSelection, importSvg. */
const ARGLESS = new Set(["deleteSelection", "importSvg"]);
const at = (page, id) => page.locator(`[id="${id}"]`).first();

/** Opens the Command panel (if closed), selects the command's category tab and its row, and returns { execute, arg(name), reset }. Args-less commands answer their form too; the caller clicks `execute`. */
export async function openCommandForm(page, id, { timeoutMs = 15000 } = {}) {
  const category = COMMAND_CATEGORY[id];
  if (category === undefined) throw new Error(`command ${id} has no known category; run discoverCommandForms`);
  const tab = at(page, `command.category.${category}`);
  if (!(await tab.isVisible().catch(() => false))) await page.getByRole("button", { name: /^(Command|Befehl)/ }).first().click({ timeout: timeoutMs });
  if ((await tab.getAttribute("aria-selected", { timeout: timeoutMs })) !== "true") await tab.click({ timeout: timeoutMs });
  const row = at(page, commandRowId(id));
  const formOpen = await at(page, commandExecuteId(id)).isVisible().catch(() => false);
  if (!formOpen) await row.waitFor({ state: "visible", timeout: timeoutMs });
  const execute = at(page, commandExecuteId(id));
  const hasForm = formOpen || await execute.waitFor({ state: "visible", timeout: 2500 }).then(() => true, () => false);
  if (!hasForm && ARGLESS.has(id)) return { execute: row, direct: true, reset: row, arg: () => { throw new Error(`${id} has no arguments`); } };
  if (!hasForm) {
    await row.click({ timeout: timeoutMs });
    await execute.waitFor({ state: "visible", timeout: timeoutMs }).catch(async error => {
      const ids = await page.evaluate(source => [...document.querySelectorAll("[id]")].map(e => e.id).filter(value => value.includes(source)).slice(0, 40), id);
      throw new Error(`${id} form did not open; ids containing it: ${JSON.stringify(ids)} (${String(error).slice(0, 80)})`);
    });
  }
  return { execute, reset: at(page, commandResetId(id)), arg: (name, part = "input") => at(page, commandArgId(id, name, part)) };
}

/** Read-only: opens each command's row and prints the ids of its form (args, execute, reset) without executing anything. */
export async function discoverCommandForms(page, ids = ["addLayer", "combineBoolean", "deleteSelection", "importSvg"]) {
  const report = {};
  for (const id of ids) {
    const category = COMMAND_CATEGORY[id];
    const tab = at(page, `command.category.${category}`);
    if (!(await tab.isVisible().catch(() => false))) await page.getByRole("button", { name: /^(Command|Befehl)/ }).first().click({ timeout: 15000 }).catch(() => {});
    await tab.click({ timeout: 8000 }).catch(() => {});
    await at(page, commandRowId(id)).click({ timeout: 8000 }).catch(() => {});
    await page.waitForTimeout(600);
    report[id] = await page.evaluate(source => [...document.querySelectorAll("[id]")].filter(e => e.id.includes(source)).map(e => `${e.id}|role=${e.getAttribute("role")}|dim=${e.getAttribute("data-dim")}`), `#editor.${id}`);
  }
  return report;
}
