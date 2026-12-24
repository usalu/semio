/** 🪞️ The project's own Vitest config with the edits of this round taken back while loading, to tell old failures from new ones. `BASELINE_CONFIG` names the config, `BASELINE_EDITS` a JSON list of [file end, current text, former text]. */
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
const loaded = (await import(pathToFileURL(process.env.BASELINE_CONFIG!).href)).default;
const config = await (typeof loaded === "function" ? loaded({ command: "serve", mode: "test" }) : loaded);
const edits = JSON.parse(readFileSync(process.env.BASELINE_EDITS!, "utf8")) as [string, string, string][];
export default { ...config, plugins: [{ name: "baseline", enforce: "pre", transform(code: string, id: string) {
  let text = code;
  for (const [file, now, before] of edits) if (decodeURIComponent(id.split("?")[0]!).endsWith(file)) { if (!text.includes(now)) throw new Error(`baseline: ${file} no longer holds the edit`); text = text.replace(now, () => before); }
  return text === code ? null : { code: text, map: null };
} }, ...(config.plugins ?? [])] };
