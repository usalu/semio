import { readFileSync } from "node:fs";
import { join } from "node:path";
import { noticeLanguagesV1 } from "../../../../../../../../../../🔨️modules/⚙️runtime/🗣️language/🟦️.ts";
import { machinePathV1 } from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import { readStoreFilesV1 } from "../🟦️.ts";
import texts from "./📖️texts.json" with { type: "json" };

const LIMITS = Object.freeze({ deadlineMilliseconds: 700, closedMilliseconds: 60_000 });
type NoticePorts = Readonly<{
  args?: readonly string[];
  read?: (path: string) => string;
  readStore?: typeof readStoreFilesV1;
  deadlineMilliseconds?: number;
  closedMilliseconds?: number;
}>;

/** 📣️ Reports when this checkout's configured shared store does not answer within the bounded read. */
export function noteSilentStoreV1(root: string, environment: NodeJS.ProcessEnv, write: (line: string) => void, ports: NoticePorts = {}): boolean {
  const read = ports.read ?? (path => readFileSync(path, "utf8"));
  let store: unknown;
  try { store = (JSON.parse(read(machinePathV1(root, ".cache", "f", "machine.json"))) as { storeRoot?: unknown }).storeRoot; }
  catch { return false; }
  const limits = {
    deadlineMilliseconds: ports.deadlineMilliseconds ?? LIMITS.deadlineMilliseconds,
    closedMilliseconds: ports.closedMilliseconds ?? LIMITS.closedMilliseconds,
  };
  if (typeof store !== "string" || store === "" || (ports.readStore ?? readStoreFilesV1)(root, [join(store, "v1", "fleet", "cache.json")], limits) !== undefined) return false;
  for (const language of noticeLanguagesV1(["en", "de"] as const, environment, ports.args ?? process.argv.slice(2))) write(texts[language]);
  return true;
}
