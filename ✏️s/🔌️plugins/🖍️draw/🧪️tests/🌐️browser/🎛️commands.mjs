/** 🎛️ Drives one Draw command form of the footer Command panel by the ids the served UI names. */
const at = (page, id) => page.locator(`[id="${id}"]`).first();

/** Opens the Command panel, selects the command's category tab and row, and returns the form's `arg(name)` and `execute` locators. */
export async function openCommandForm(page, { prefix, category, command, panelLabel }, timeout = 15000) {
  const tab = at(page, `command.category.${category}`);
  if (!(await tab.isVisible().catch(() => false))) await page.getByRole("button", { name: new RegExp(`^(${Object.values(panelLabel).join("|")})`) }).first().click({ timeout });
  if ((await tab.getAttribute("aria-selected", { timeout })) !== "true") await tab.click({ timeout });
  const execute = at(page, `command-${prefix}${command}-execute`);
  if (!(await execute.isVisible().catch(() => false))) {
    await at(page, `command.${prefix}${command}`).click({ timeout });
    await execute.waitFor({ state: "visible", timeout });
  }
  return { execute, arg: name => at(page, `command.${prefix}${command}.arg.${name}.input`) };
}
