/** [DEBUG] Writes the projection of every subject of style-paint (what the runner compares with the oracle) as JSON to $OUT. */
import { writeFileSync } from "node:fs";
const R = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const adapter = (await import(`${R}/🧪️tests/🎭️style-paint/🟦️.ts`)).default;
const out: Record<string, unknown> = {};
for (const [name, scenario] of Object.entries<any>(adapter.scenarios)) { try { const r = await scenario.subject({}); out[name] = r.projection; } catch (e) { out[name] = { error: String((e as Error).message).slice(0, 400) }; } }
writeFileSync(process.env.OUT!, JSON.stringify(out));
console.log("projections", Object.keys(out).length);
