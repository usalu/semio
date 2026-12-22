import {appendFileSync} from "node:fs";

export type DetachedProgressV1 = Readonly<{
 phase: "queue" | "graph-read" | "running" | "compile";
 completed: number | null;
 total: number | null;
 detail: string | null;
}>;

export const DETACHED_PROGRESS_FILE_V1 = "SEMIO_DETACHED_PROGRESS";

/** 📶️ Appends progress from the build or its descendants to the run's machine-local event stream. */
export function emitDetachedProgressV1(
 phase: DetachedProgressV1["phase"], environment: NodeJS.ProcessEnv, detail?: string,
): void {
 const path = environment[DETACHED_PROGRESS_FILE_V1];
 if (path === undefined) return;
 try { appendProgress(path, {phase, completed:null, total:null, detail:detail?.slice(0,256) || null}); } catch {}
}

export function appendProgress(path: string, progress: DetachedProgressV1): void {
 appendFileSync(path, JSON.stringify({...progress, atMs:Date.now()})+"\n");
}

/** 🔢️ Translates native driver, Cargo and Bazel progress into observed counts. */
export function compileOutputProgressV1(line: string): DetachedProgressV1 | undefined {
 const plain = line.replace(/\x1b\[[0-?]*[ -/]*[@-~]/gu, "").trim();
 const native = /(?:^|:\s+)\[native-build\] (\d+) unit\(s\) (?:compiled|processed), /u.exec(plain);
 if (native && Number.isSafeInteger(Number(native[1])))
  return {phase:"compile", completed:Number(native[1]), total:null, detail:null};
 const counted = /^(?:Building\s+\[[^\]]*\]\s*(\d+)\s*\/\s*(\d+):?\s*|\[([\d,]+)\s*\/\s*([\d,]+)\]\s*)(.*)$/u.exec(plain);
 if (counted) {
  const number = (text: string) => Number(text.replaceAll(",", ""));
  const completed = number((counted[1] ?? counted[3])!);
  const total = number((counted[2] ?? counted[4])!);
  if (Number.isSafeInteger(completed) && Number.isSafeInteger(total) && total > 0 && completed <= total)
   return {phase:"compile", completed, total, detail:counted[5]!.slice(0,256) || null};
 }
 const unit = /^(?:Compiling|Checking)\s+([A-Za-z0-9_.-]+ v\d\S*(?:\s+\(.+\))?)$/u.exec(plain);
 if (unit) return {phase:"compile", completed:null, total:null, detail:unit[1]!.slice(0,256)};
}
