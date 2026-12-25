// 📦️ A step for session.ts: open each file of units-ifc.py (in `<dir>/ifc`) and compare counts and lengths. (1223f: IFC length units, site offset)
for (const name of ["metre", "millimetre", "foot", "far-site"]) {
  await driver.boot(); try { await driver.chooseFile(`${globalThis.dir}/ifc/house-${name}.ifc`, () => driver.command("openWith").catch(() => page.keyboard.press("ControlOrMeta+o"))); await page.waitForTimeout(30000); log(name, await driver.counts()); await driver.show("world"); await page.waitForTimeout(3000); await shot(`ifc-${name}`); await driver.show("plan"); await shot(`ifc-${name}-plan`); }
  catch (error) { log(name, "FAILED", String(error.message).slice(0, 200)); await shot(`ifc-${name}-failed`); }
}
