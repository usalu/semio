const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { readFileSync } = await import("node:fs");
for (const name of process.argv.slice(2)) {
const adapter = (await import(`${S}/🧪️tests/${name}/🟦️.ts`)).default;
const declared = [...readFileSync(`${S}/🧪️tests/${name}/🥒️.feature`, "utf8").matchAll(/@id-([a-z-]+)/g)].map((m) => m[1]!);
let failed = 0;
for (const id of declared) {
  try {
    await adapter.scenarios[id].subject();
    console.log("ok  ", id);
  } catch (error) {
    failed++;
    console.log("FAIL", id, (error as Error).message.slice(0, 1500));
  }
}
console.log(`${name}: ${declared.length} scenarios, ${failed} failed, ${Object.keys(adapter.scenarios).length} implemented`);
}
