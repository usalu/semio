import {join} from "node:path";
import {requireDeclaredCacheSegmentsV1} from "../💾️storage/🧾️ledger/🟦️.ts";

/** ⚡️ The single repository cache root shared by every tool, agent and dev (`.🧬semio/🦑️repo/⚡️cache/…`); it refuses every home the cache ledger does not declare. */
export function repoCacheDirectory(repoRoot: string, ...segments: string[]): string {
  requireDeclaredCacheSegmentsV1(segments);
  return join(repoRoot, ".🧬semio", "🦑️repo", "⚡️cache", ...segments);
}

