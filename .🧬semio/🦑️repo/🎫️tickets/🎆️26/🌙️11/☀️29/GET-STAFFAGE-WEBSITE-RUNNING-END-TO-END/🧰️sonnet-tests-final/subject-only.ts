const adapter: any = (await import(process.argv[2]!)).default;
const scenarios = adapter.scenarios ?? adapter;
let red = 0;
for (const name of process.argv.slice(3)) {
  const t = Date.now();
  try {
    const out = await scenarios[name].subject({});
    const p = JSON.stringify(out.projection);
    console.log(name, "subject ran", `projection ${p.slice(0, 300)}`, `raw ${out.raw === undefined ? 0 : out.raw.length} bytes`, `${Date.now() - t} ms`);
    if (Array.isArray(out.projection) && out.projection.length > 0) red += 1;
  } catch (error) { red += 1; console.log(name, "FAIL", String((error as Error).stack).slice(0, 800)); }
}
process.exit(red ? 1 : 0);
