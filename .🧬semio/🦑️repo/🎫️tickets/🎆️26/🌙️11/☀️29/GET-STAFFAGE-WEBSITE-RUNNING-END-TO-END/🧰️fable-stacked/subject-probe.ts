/** 🔎️ Runs the subjects of one staffage test adapter and prints their projections or errors: `bun subject-probe.ts <test folder name> [scenario,…]`. */
const adapter = (await import(`../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/${process.argv[2]}/🟦️.ts`)).default as { scenarios: Record<string, { subject: () => unknown }> };
const wanted = process.argv[3]?.split(",");
for (const [id, scenario] of Object.entries(adapter.scenarios ?? {})) {
  if (wanted !== undefined && !wanted.includes(id)) continue;
  try {
    console.log(id, JSON.stringify(await scenario.subject()));
  } catch (error) {
    console.log(id, "ERROR", (error as Error).message.slice(0, 3000));
  }
}
