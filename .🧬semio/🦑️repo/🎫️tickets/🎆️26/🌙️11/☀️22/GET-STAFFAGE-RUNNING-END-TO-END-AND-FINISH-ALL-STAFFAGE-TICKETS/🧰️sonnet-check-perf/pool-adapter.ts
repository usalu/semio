import adapter from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧵️check-pool-memory/🟦️.ts";
const a = adapter as unknown as { scenarios?: Record<string, { subject: () => unknown }> };
console.log(Object.keys(adapter as object));
for (const [id, s] of Object.entries(a.scenarios ?? {})) console.log(id, JSON.stringify(await s.subject()));
process.exit(0);
