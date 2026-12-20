/** 🎛️ Drives one Draw command form of the footer Command panel by the ids the served UI names. */
const at = (page, id) => page.locator(`[id="${id}"]`).first();

/** 🧭 Opens the command category and returns its row without invoking the command. */
export async function openCommandRow(page, { prefix, category, command, panelLabel }, timeout = 15000) {
  const tab = at(page, `command.category.${category}`);
  if (!(await tab.isVisible().catch(() => false))) await page.getByRole("button", { name: new RegExp(`^(${Object.values(panelLabel).join("|")})`) }).first().click({ timeout });
  if ((await tab.getAttribute("aria-selected", { timeout })) !== "true") await tab.click({ timeout });
  return at(page, `command.${prefix}${command}`);
}

/** 📝 Opens the selected command's argument form and returns its controls. */
export async function openCommandForm(page, request, timeout = 15000) {
  const row = await openCommandRow(page, request, timeout);
  const { prefix, command } = request;
  const execute = at(page, `command-${prefix}${command}-execute`);
  if (!(await execute.isVisible().catch(() => false))) {
    await row.click({ timeout });
    await execute.waitFor({ state: "visible", timeout });
  }
  return { execute, arg: name => at(page, `command.${prefix}${command}.arg.${name}.input`) };
}
