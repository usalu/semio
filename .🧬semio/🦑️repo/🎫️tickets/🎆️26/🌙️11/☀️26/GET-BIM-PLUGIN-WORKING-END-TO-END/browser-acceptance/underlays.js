// 🖇️ A step for session.ts: PDF, DXF and picture underlays: import, see, fade, undo. (1223e: underlays; command ids importUnderlay, setUnderlayOpacity)
const dir = `${globalThis.dir}/underlays`; await Bun.$`mkdir -p ${dir}`;
await Bun.write(`${dir}/plan.dxf`, ["0","SECTION","2","ENTITIES","0","LINE","8","0","10","0","20","0","11","8","21","0","0","LINE","8","0","10","8","20","0","11","8","21","6","0","ENDSEC","0","EOF",""].join("\n"));
await Bun.write(`${dir}/plan.png`, Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAFElEQVR4nGNgYGD4DwQMIALEAAAwBgf9B9rl3AAAAABJRU5ErkJggg==", "base64"));
await Bun.write(`${dir}/plan.pdf`, Bun.file(`${process.env.HOME}/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️sheets/🏠️room/sheets.pdf`));
await driver.boot(); await driver.addStorey();
for (const name of ["plan.dxf", "plan.pdf", "plan.png"]) {
  const before = await driver.picture("plan");
  try { await driver.chooseFile(`${dir}/${name}`, () => driver.command("importUnderlay")); await page.waitForTimeout(6000); const after = await driver.picture("plan"); log(name, (await driver.same(before, after)) ? "NOT VISIBLE" : "visible"); await shot(`underlay-${name.split(".")[1]}`); await driver.undo(1); log(name, "undo restores", await driver.same(before, await driver.picture("plan"))); }
  catch (error) { log(name, "FAILED", String(error.message).slice(0, 200)); await shot(`underlay-${name.split(".")[1]}-failed`); }
}
