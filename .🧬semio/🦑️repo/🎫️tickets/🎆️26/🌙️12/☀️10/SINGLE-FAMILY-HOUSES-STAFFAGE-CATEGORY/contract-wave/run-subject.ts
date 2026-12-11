const [file, scenario] = process.argv.slice(2);
const mod = await import(file!);
const adapter: any = mod.default;
const entry = (adapter.scenarios ?? adapter).scenarios?.[scenario!] ?? adapter.scenarios?.[scenario!];
try { console.log(JSON.stringify(await entry.subject({}), null, 1).slice(0, 1500)); } catch (e: any) { console.log("ERR", e.message, e.stack?.split("\n").slice(0, 6).join("\n")); }
