import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";

export const shellRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost";
export const root = join(homedir(), ".rb/pg", shellRoot);
const files = [
  ["🧵️backbone-worker/📬️document-event-messages/🟦️.ts", "4f9a12eff421d040e957ada1ab24c52375918060b6e0c982acac57a759c98723"],
  ["🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts", "465a7f11c4eb22f6d125e3055a202ed5c3f45ca403ba014f3d93fa6a2a099ab5"],
  ["🗃️browser-documents/🟦️.tsx", "a90f81812eecbd4950b4f64504d825848c801f832df1a1e9554838352015a5da"],
];
const sha = (text) => createHash("sha256").update(text).digest("hex");
function replaceOnce(source, before, after) {
  if (source.split(before).length !== 2) throw new Error("overlay anchor mismatch");
  return source.replace(before, after);
}
export function transform(sources) {
  if (sources.length !== files.length) throw new Error("expected three pinned files");
  for (let i = 0; i < files.length; i++) if (sha(sources[i]) !== files[i][1]) throw new Error(`pinned source hash mismatch: ${files[i][0]}`);
  const result = [...sources];
  result[0] = replaceOnce(result[0], `              }, signal);`, `              }, signal, (phase, completed, total) => {
                if (current() && replacementCurrent() && !signal.aborted) ports.folderProgress(phase, completed, total);
              });`);
  result[1] = replaceOnce(result[1], `      history: () => refreshHistorySnapshot(program),`, `      folderProgress: (phase: "transfer" | "load", completed: number, total: number) => {
        if (current() && !signal?.aborted) showLoad({ completed, total: phase === "transfer" ? total : 0 });
      },
      history: () => refreshHistorySnapshot(program),`);
  result[2] = replaceOnce(result[2], `      <progress aria-label={title} {...(progress === null || progress.total <= 0 ? {} : { value: progress.done, max: progress.total })} />`, `      <progress aria-label={title} {...(progress === null || progress.total <= 0 ? {} : { value: progress.done, max: progress.total })} />
      {progress === null ? null : <p role="status">{progress.total > 0
        ? (locale.toLowerCase().startsWith("de") ? progress.done + " von " + progress.total : progress.done + " of " + progress.total)
        : (locale.toLowerCase().startsWith("de") ? progress.done + " Arbeitseinheiten" : progress.done + " work units")}</p>}`);
  const expected = ["efd7cb58721829d1ef104e21d104d64f29e62a0dca8228a379b84f10aeb5a104", "ea772d5f2b6d3416b7a64d9ebbbdc633bd85817e877695b1d096aa2a14383311", "a83524704f16188e82bc2c10fee148f5458a27e51c82b0041408b4d1f46f807e"];
  for (let i = 0; i < result.length; i++) if (sha(result[i]) !== expected[i]) throw new Error(`transformed source hash mismatch: ${files[i][0]}`);
  return result;
}
export async function sourceOverlay(directory) {
  const paths = files.map(([path]) => join(directory, path));
  const source = await Promise.all(paths.map(path => readFile(path, "utf8")));
  return transform(source).map((code, i) => ({ path: paths[i], original: source[i], code }));
}
export async function inspect() {
  return (await sourceOverlay(root)).map(({ path, original, code }) => ({ path, before: sha(original), after: sha(code) }));
}
if (import.meta.main) console.log(JSON.stringify(await inspect(), null, 2));
