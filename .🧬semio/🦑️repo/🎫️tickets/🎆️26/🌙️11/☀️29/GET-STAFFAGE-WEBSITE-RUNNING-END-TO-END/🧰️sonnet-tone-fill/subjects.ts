/** [DEBUG] Runs every subject of the style-paint case and prints the error of each failing one. Usage: bun subjects.ts [scenario...] */
const R = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const adapter = (await import(`${R}/🧪️tests/${process.env.CASE ?? "🎭️style-paint"}/🟦️.ts`)).default;
const only = process.argv.slice(2);
for (const [name, scenario] of Object.entries<any>(adapter.scenarios)) {
  if (only.length > 0 && !only.includes(name)) continue;
  try { const out = await scenario.subject({}); console.log("OK", name, JSON.stringify(out).slice(0, 200)); } catch (e) { console.log("FAIL", name, String((e as Error).message).slice(0, 1500)); }
}
