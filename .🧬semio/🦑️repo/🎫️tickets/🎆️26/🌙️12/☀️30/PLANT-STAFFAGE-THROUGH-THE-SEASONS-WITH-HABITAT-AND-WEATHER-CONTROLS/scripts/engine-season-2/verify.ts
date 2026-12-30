/** ✅️ One process for the whole proof: every adapter scenario and the file rules of every season file (`--attach` adds the per-stage attachment rule). */
const T = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { runCheck } = await import(`${S}/🔨️modules/🍂️season/🩺️check/🟦️.ts`);
const { readdirSync, existsSync } = await import("node:fs");
const attach = process.argv.includes("--attach") ? ["--attach"] : [];
const asked = process.argv.slice(2).filter((arg) => !arg.startsWith("-"));
await import(`${T}/scripts/engine-season/adapters.ts`);
for (const id of readdirSync(`${S}/🗂️catalog/🌳️vegetation`).filter((id) => asked.length === 0 || asked.includes(id))) {
  if (!existsSync(`${S}/🗂️catalog/🌳️vegetation/${id}/🍂️season/🔣️.json`)) continue;
  const [from, lines] = [Date.now(), [] as string[]];
  try {
    await runCheck(["--asset", id, "--static", "--quiet", ...attach], (line: string) => lines.push(line));
  } catch (error) {
    lines.push(`ERROR ${(error as Error).message}`);
  }
  const kinds = new Map<string, number>();
  for (const line of lines.slice(0, -1)) {
    const kind = line.includes("stay grey") ? "grey" : line.includes("touch neither") ? "loose part" : line.includes("are detached") ? "detached in a stage" : line.includes("below the printable") ? "printable" : line.slice(0, 60);
    kinds.set(kind, (kinds.get(kind) ?? 0) + 1);
  }
  console.log(`${lines.at(-1)} (${((Date.now() - from) / 1000).toFixed(0)} s) ${[...kinds].map(([kind, n]) => `${kind} ${n}`).join(", ")}`);
}
