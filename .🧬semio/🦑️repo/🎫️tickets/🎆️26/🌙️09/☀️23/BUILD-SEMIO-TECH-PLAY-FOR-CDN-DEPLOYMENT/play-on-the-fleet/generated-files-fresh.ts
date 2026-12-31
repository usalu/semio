import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

/** 🌱️ Compares the generated files that play's components compile with what their generators would write today. Calls the generators' own planning functions as a library and writes nothing. One line per generator; a generator whose functions cannot be called says why. */
const root = resolve(import.meta.dir, "../../../../../../../.."), M = join(root, "🧰️framework/🔨️modules"), plugins = "✏️s/🔌️plugins";
const text = (value: unknown): string => String((value as Error)?.message ?? value).split("\n")[0]!.slice(0, 220);
type Node = Readonly<{ path: string; nodeKind?: string; bytesBase64: string }>;
const judge = (nodes: readonly Node[]): string => {
  const files = nodes.filter(node => node.nodeKind !== "directory"), changed = files.filter(node => !existsSync(join(root, node.path)) || !readFileSync(join(root, node.path)).equals(Buffer.from(node.bytesBase64, "base64")));
  return changed.length ? `STALE ${changed.length} of ${files.length}: ${changed.slice(0, 4).map(node => node.path.split("/").slice(-3).join("/")).join(", ")}` : `fresh, ${files.length} files`;
};
const graph = async (owner: string): Promise<string> => {
  const { readGraphOutputCatalog } = await import(join(M, "🕸️graph/🛂️manifest/📇️catalog/🟦️.ts")), { renderGraphArtifacts } = await import(join(M, "🕸️graph/🛂️manifest/📽️projection/🟦️.ts"));
  const rendered = renderGraphArtifacts(root, join(root, owner, "🤖️generated"), readGraphOutputCatalog(join(root, owner, "🛂️manifest/📇️outputs.json")), false);
  return judge(rendered.artifacts.map((artifact: { path: string; content: string }) => ({ path: artifact.path.slice(root.length + 1), bytesBase64: Buffer.from(artifact.content).toString("base64") })));
};
const rows: Record<string, () => Promise<string>> = {
  "actor-typegen": async () => { const { actorTypegenContent } = await import(join(M, "🎭️actor/🧬️typegen/🏃️execution/🟦️.ts")), { actorTypegenPlan } = await import(join(M, "🎭️actor/🧬️typegen/📋️plan/🟦️.ts")); return judge(actorTypegenPlan(root, actorTypegenContent()).nodes); },
  "ui-contract": async () => { const { renderUiContractTypegenV1 } = await import(join(M, "🖱️ui/🧬️contract/🧬️schema/🟦️projection/🖨️render/🟦️.ts")); return judge([{ path: "🧰️framework/🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts", bytesBase64: Buffer.from(renderUiContractTypegenV1()).toString("base64") }]); },
  "schema-entity-catalog": async () => { const { generatedTargets } = await import(join(M, "🧬️schema/🏷️entity-kinds/📋️plan/🟦️.ts")), { readEntityCatalog } = await import(join(M, "🧬️schema/🏷️entity-kinds/📥️source/🟦️.ts")); return judge(generatedTargets(readEntityCatalog(root)).map((target: { path: string; content: string }) => ({ path: target.path.slice(root.length + 1), bytesBase64: Buffer.from(target.content).toString("base64") }))); },
  "ui-axes": async () => { const file = join(M, "🖱️ui/🎚️axes/📋️plan/🟦️.ts"), { uiAxesPreview, uiAxesTargets } = await import(file), source = readFileSync(join(M, "🖱️ui/🎚️axes/📜️script.ts"), "utf8").match(/readUiAxes[^}]*\}\s*from\s*"([^"]+)"/u)![1]!, { readUiAxes } = await import(resolve(M, "🖱️ui/🎚️axes", source)); return judge(uiAxesPreview(root, uiAxesTargets(root, readUiAxes(root))).nodes); },
  "styling-tokens": async () => { (await import(join(M, "🖱️ui/🎨️styling/📽️projection/🟦️.ts"))).checkStylingArtifacts(); return "fresh, by its own check"; },
  "assets-build": async () => { (await import(join(M, "🖼️assets/🏗️builder/📦️publication/🟦️.ts"))).checkAssetArtifacts(); return "fresh, by its own check"; },
  ...Object.fromEntries([["jack", `${plugins}/🔱️trinity/🗿️artifacts/🔌️jack`], ["rewriting", `${plugins}/🔱️trinity/🗿️artifacts/♻️rewriting`], ["drawing", `${plugins}/🖍️draw/🗿️artifacts/🖍️drawing`], ["flow", "🌎️hub/🧩️compositions/🌊️flow"], ...process.argv.slice(2).map(path => [path.split("/").slice(-1)[0]!, path])].map(([name, owner]) => [`graph ${name}`, () => graph(owner!)])),
};
for (const [name, run] of Object.entries(rows)) { let said: string; try { said = await run(); } catch (error) { said = `NOT JUDGED or stale: ${text(error)}`; } console.log(`${name} | ${said}`); }
