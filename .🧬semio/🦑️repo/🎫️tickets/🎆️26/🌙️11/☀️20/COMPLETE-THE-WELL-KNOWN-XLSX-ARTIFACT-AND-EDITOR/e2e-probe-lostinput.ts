import {join} from "node:path";
import {session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";

const passes = Number(process.env.PASSES ?? 3), rowsTotal = Number(process.env.ROWS ?? 30);
const out = join(import.meta.dir, "🗑️generated/e2e/probe-lostinput");
const s = await session("en", process.env.SERVE ?? "http://127.0.0.1:6072/", out);
const w = workbook(s), {page} = s;
const info = (ref: string) => page.evaluate(ref => { const c = document.querySelector<HTMLInputElement>(`[role="grid"][aria-label="Calc"] input[aria-label="${ref}"]`); return c ? {v: c.value, dirty: c.hasAttribute("data-draft-dirty"), id: c.getAttribute("data-ui-node-id")} : null; }, ref);
let losses = 0;
try {
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  await s.waitFor(60_000, async () => (await w.value("Calc", "A1")) !== null);
  for (let pass = 1; pass <= passes; pass += 1) for (let row = 1; row <= rowsTotal; row += 1) {
    const ref = `C${row}`, text = `p${pass}r${row}`;
    await w.reveal("Calc", ref);
    const input = w.cell("Calc", ref);
    const before = await info(ref);
    await input.fill(text);
    const afterFill = await info(ref);
    await input.press("Enter");
    const afterEnter = await info(ref);
    await input.blur().catch(() => undefined);
    const ok = await s.waitFor(20_000, async () => { const i = await info(ref); return !!i && i.v === text && !i.dirty; });
    const last = await info(ref);
    if (!ok) { losses += 1; console.log(`LOSS pass=${pass} ${ref} text=${text} before=${JSON.stringify(before)} fill=${JSON.stringify(afterFill)} enter=${JSON.stringify(afterEnter)} final=${JSON.stringify(last)} notices=${JSON.stringify((await s.notices()).slice(-2))}`); }
  }
  console.log(`RESULT losses=${losses} of ${passes * rowsTotal}`);
} finally { await s.browser.close(); }
process.exit(losses === 0 ? 0 : 1);
