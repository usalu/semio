import { join } from "node:path";
import { readComponentSourceVerdictAsyncV1 } from "../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";

/** 🧬️ Verifies the held Draw component against the live sources selected for its native build. */
export async function verifyDrawNativeSourcesV1(workspace: string, viteOutput: string, signal?: AbortSignal, progress?: (done: number, total: number) => void): Promise<void> {
  const verdict = await readComponentSourceVerdictAsyncV1(join(viteOutput, "🔌️plugin-modules", "🖍️draw"), workspace, {}, signal, progress);
  if (verdict.kind === "unattested") throw new Error(`Draw native build cannot be attested (${verdict.reason}). Rebuild the Draw browser distribution.`);
  if (verdict.kind === "stale") throw new Error(`Draw native build has ${verdict.changedCount} changed source inputs, including ${verdict.changed[0]!.path}. Rebuild the Draw browser distribution.`);
}
