/** 🧺️ Runs the mutation-aggregate laws of EN 1991 natively, without the graph-backed test host. */
const tests = "../../../../../../../✏️s/🔌️plugins/📕️norm/🧪️tests";
await import(`${tests}/🧬️mutation-aggregate/🟦️.ts`);
const { runLaws } = await import(`${tests}/🧰️law-harness/🟦️.ts`);
console.log(JSON.stringify((await runLaws(process.argv.slice(2))).projection.laws));
