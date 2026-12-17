/** 🧪 Snapshot a bounded set of live raw scanner inputs and authored results. */
import {createHash} from "node:crypto";
import {readFileSync, statSync, writeFileSync} from "node:fs";
import {join} from "node:path";

const root = process.cwd();
const law = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🚷️raw-process-spawn");
const scanner = await import(join(law, "🟦️.ts"));
const tools = join(root, "🧰️framework/🔨️modules/🏃️process/🧰️tools");
const {toolScanLanguageV1} = await import(join(tools, "🔍️scan/🟦️.ts"));
const {TOOL_REGISTRY_V1} = await import(join(tools, "📖️registry/🟦️.ts"));
const configuration = scanner.PROCESS_ALLOWLIST_V1;
const listing: string[] = scanner.listProcessSpawnFilesV1(root, configuration);
const languages = ["ts", "rust", "go", "python"] as const;
type Language = (typeof languages)[number];
const counts = Object.fromEntries(languages.map(language => [language, {sampled: 0, withSites: 0, sites: 0, eligible: 0, examined: 0}]));
const paths = listing.flatMap((path, ordinal) => {
  const language = toolScanLanguageV1(path) as Language | undefined;
  if (language === undefined || !languages.includes(language) || path.split("/").at(-1)?.startsWith(".")
      || path.split("/").some(part => TOOL_REGISTRY_V1.scan.ignoredSegments.includes(part))) return [];
  counts[language]!.eligible++;
  return [{path, ordinal, language, rank: createHash("sha256").update(path).digest("hex")}];
});
paths.sort((a,b) => a.rank < b.rank ? -1 : a.rank > b.rank ? 1 : a.ordinal - b.ordinal);
const seen = new Set<string>();
const input: {path: string; ordinal: number; text: string; language: Language}[] = [];
const perLanguageBytes = Object.fromEntries(languages.map(language => [language, 0]));
for (const {path, ordinal, language} of paths) {
  const count = counts[language]!;
  if (seen.has(path) || count.examined >= 5_000 || count.withSites >= 72 && count.sampled - count.withSites >= 20) continue;
  seen.add(path);
  count.examined++;
  let text: string;
  try {
    const stat = statSync(join(root, path));
    if (!stat.isFile() || stat.size > 512_000) continue;
    text = readFileSync(join(root, path), "utf8");
  } catch { continue; }
  const sites = scanner.scanProcessStartsV1(path, text);
  if (sites.length ? count.withSites >= 72 : count.sampled - count.withSites >= 20) continue;
  const bytes = Buffer.byteLength(text);
  if (perLanguageBytes[language]! + bytes > 4_000_000) continue;
  perLanguageBytes[language]! += bytes;
  count.sampled++;
  count.sites += sites.length;
  count.withSites += Number(sites.length > 0);
  input.push({path, ordinal, text, language});
}
input.sort((a,b) => a.ordinal - b.ordinal);
const sources = new Map(input.map(file => [file.path, file.text]));
const registered = scanner.scanRepositoryProcessStartsV1(root, input.map(file => file.path),
  TOOL_REGISTRY_V1, configuration, path => sources.get(path));
const verdict = scanner.judgeProcessStartsV1(registered.sites, TOOL_REGISTRY_V1, configuration);
const snapshot = JSON.stringify({input, scan: registered, verdict, counts});
writeFileSync(join(import.meta.dir, "🗑️generated", "tool-spawns-live-raw.json"), snapshot);
console.log(JSON.stringify({listing: listing.length, bytes: snapshot.length, counts,
  sha256: createHash("sha256").update(snapshot).digest("hex")}));
