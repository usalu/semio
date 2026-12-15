const [folder, ...ids] = process.argv.slice(2);
const adapter = (await import(`../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🧪️tests/${folder}/🟦️.ts`)).default;
for (const [id, s] of Object.entries(adapter.scenarios) as [string, any][]) {
  if (ids.length && !ids.includes(id)) continue;
  for (const role of ["subject", "oracle"]) {
    if (!s[role]) continue;
    try { console.log(id, role, "OK", JSON.stringify((await s[role]({})).projection).slice(0, 200)); } catch (e) { console.log(id, role, "FAIL", String((e as Error).message).slice(0, 400)); }
  }
}
