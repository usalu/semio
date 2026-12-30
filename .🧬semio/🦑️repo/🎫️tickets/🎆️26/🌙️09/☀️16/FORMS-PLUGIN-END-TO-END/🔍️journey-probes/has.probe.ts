import { Forms, backup, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";
test.use({ locale: "en-US", viewport: { width: 1440, height: 900 } });
test("rules", async ({ page }, info) => {
  const forms = new Forms(page, "en", info);
  await forms.open();
  await forms.restore(backup("large", "Large", { steps: Array.from({ length: 40 }, (_, p) => ({ id: `p${p}`, title: `Page ${p + 1}`, blocks: Array.from({ length: 50 }, (_, q) => ({ id: `q${p}-${q}`, label: `Question ${p * 50 + q + 1}`, kind: "text" })) })) } as never));
  await forms.mode("design");
  await page.waitForTimeout(3000);
  const measure = () => page.evaluate(() => { const list = document.querySelector(".semio-block-list-host ul")!; const start = performance.now(); for (let i = 0; i < 30; i++) { const li = document.createElement("li"); li.textContent = "x"; list.append(li); document.body.getBoundingClientRect(); li.remove(); document.body.getBoundingClientRect(); } return (performance.now() - start) / 60; });
  console.log("RESULT all", (await measure()).toFixed(2));
  const rules = await page.evaluate(() => {
    const out: string[] = []; const w = window as any; w.hasRules = [];
    const walk = (group: any) => { for (const rule of [...group.cssRules]) { if (rule.selectorText?.includes(":has(")) { w.hasRules.push(rule); out.push(rule.selectorText); } else if (rule.cssRules) walk(rule); } };
    for (const sheet of [...document.styleSheets]) try { walk(sheet); } catch {}
    return out;
  });
  const set = (index: number, off: boolean) => page.evaluate(([index, off]) => { const w = window as any, rule = w.hasRules[index as number]; w.kept ??= []; if (off) { w.kept[index as number] = rule.selectorText; rule.selectorText = ".never-matches"; } else rule.selectorText = w.kept[index as number]; }, [index, off] as const);
  const off = async (pattern: RegExp) => { for (let i = 0; i < rules.length; i++) if (pattern.test(rules[i]!)) await set(i, true); };
  const groups: [string, RegExp][] = [["graph nodes", /react-flow/], ["any parent", /^:has/], ["fullscreen", /^\.fullscreen/], ["panel", /^\[data-slot="panel/], ["info box", /introduction-info/], ["dialog", /dialog-content/], ["slider", /slider/], ["responses", /forms-responses/], ["tree hover", /tree-hover-path/], ["step card", /step-card/]];
  for (const [name, pattern] of groups) { await off(pattern); console.log("RESULT without", name, (await measure()).toFixed(2)); }
});
