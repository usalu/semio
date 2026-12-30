/** 🧰️ Runs the laws of one shared norm feature suite natively and reports each law, so a run of zero laws is visible. */
const tests = "../../../../../../../✏️s/🔌️plugins/📕️norm/🧪️tests";
const suite = process.argv[2]!;
await import(`${tests}/${suite}/🟦️.ts`);
const { runLaws } = await import(`${tests}/🧰️law-harness/🟦️.ts`);
const { laws } = (await runLaws()).projection;
console.log(`${suite}: ${laws.length} laws passed`);
if (laws.length === 0) process.exit(1);
