/** usage: bun subject.ts <test file> <scenario>… : runs only the subject of scenarios without an oracle */
const [file, ...names] = process.argv.slice(2);
const scenarios = (await import(file!)).default.scenarios;
for (const name of names) { try { console.log(name, "PASS", JSON.stringify(await scenarios[name].subject({}))); } catch (e) { console.log(name, "FAIL", String(e).slice(0, 400)); } }
process.exit(0);
