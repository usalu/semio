import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join, normalize } from "node:path";

export const elementsRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const files = [
  ["🧵️TaskManager/🟦️.tsx", "e5216de63bcb42febc4da06f359f5cbd7e9f7e8d0bc11af41c9beb726de35f0a"],
  ["🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx", "c48541fa5bf792d5d629954da01c1472db6b27c0e2aaeb52b9d9bee33c1de35e"],
  ["🏛️ShellHost/🔶️core/🟦️.tsx", "e0de07c0d51b9d9bcc89b7f6503414b58abee7e783b9ca0e3ba3c908ebe7f2ef"],
  ["🏛️ShellHost/🟦️.tsx", "3b9e4a44cea427a29d962cd3a54414e749c6467375bc07d6f71702b7cc487888"],
];
const sha = (text) => createHash("sha256").update(text).digest("hex");
function replaceOnce(source, before, after) {
  if (source.split(before).length !== 2) throw new Error("import overlay anchor mismatch");
  return source.replace(before, after);
}
const refs = "documentTransfersRef, documentTransferTasksRef, taskManagerListenersRef";
export function transform(sources) {
  if (sources.length !== files.length) throw new Error("expected four pinned files");
  for (let i = 0; i < files.length; i++) if (sha(sources[i]) !== files[i][1]) throw new Error(`pinned import source hash mismatch: ${files[i][0]}`);
  const result = [...sources];
  result[0] = replaceOnce(result[0], `  readonly lane?: "documentTransfer" | "documentExport";\n  readonly archiveLoad?: TaskManagerArchiveLoadV1;`, `  readonly lane?: "documentTransfer" | "documentExport";\n  readonly archiveLoad?: TaskManagerArchiveLoadV1;\n  readonly intent?: "archive-import";`);
  result[1] = replaceOnce(result[1], `lane: TaskManagerDocumentTransferV1["lane"] = "documentTransfer"): { readonly signal:`, `lane: TaskManagerDocumentTransferV1["lane"] = "documentTransfer", intent?: TaskManagerDocumentTransferV1["intent"]): { readonly signal:`);
  result[1] = replaceOnce(result[1], `progress: null, cancelling: false, lane }, abort`, `progress: null, cancelling: false, lane, intent }, abort`);
  result[1] = replaceOnce(result[1], 'progress: (completed, total, archiveLoad) => update({ progress: { completed, total, text: `${completed}/${total ?? "?"}` }, ...(archiveLoad ? { archiveLoad } : {}) }),', 'progress: (completed, total, archiveLoad) => { if (!abort.signal.aborted) update({ progress: { completed, total, text: `${completed}/${total ?? "?"}` }, archiveLoad }); },');
  result[1] = replaceOnce(result[1], `const task = trackDocumentTransfer(picked.name, owned.target.pluginId);`, `const task = trackDocumentTransfer(picked.name, owned.target.pluginId, "documentTransfer", "archive-import");`);
  result[1] = replaceOnce(result[1], `task.progress(status.completed, status.total > 0 ? status.total : null, { instanceId: archiveInstanceId`, `task.progress(status.completed, null, { instanceId: archiveInstanceId`);
  const anchor = `localDataDir, openDocumentSessionsRef, syncStatusByDocumentId, documentTransferRef, documentEdited`;
  const replacement = `localDataDir, openDocumentSessionsRef, syncStatusByDocumentId, documentTransferRef, ${refs}, documentEdited`;
  if (result[2].split(anchor).length !== 3) throw new Error("core refs anchor mismatch");
  result[2] = result[2].replaceAll(anchor, replacement);
  result[3] = replaceOnce(result[3], anchor, replacement);
  result[3] = replaceOnce(result[3], `function FrameworkOsShellInner(props: FrameworkOsShellInnerProps) {`, `function ArchiveImportProgressV1({ documentTransfersRef: entries, documentTransferTasksRef: tasks, taskManagerListenersRef: listeners, locale }: Pick<ReturnType<typeof useCoreState>, "documentTransfersRef" | "documentTransferTasksRef" | "taskManagerListenersRef"> & { locale: string }) {
  const subscribe = React.useCallback((listener: () => void) => { listeners.current.add(listener); return () => { listeners.current.delete(listener); }; }, [listeners]);
  const get = React.useCallback(() => tasks.current, [tasks]);
  const snapshot = React.useSyncExternalStore(subscribe, get, get);
  const imports = snapshot.flatMap((task) => {
    const entry = entries.current.get(task.id.slice("documentTransfer:".length));
    return entry?.transfer.intent === "archive-import" ? [entry] : [];
  });
  const de = locale.toLowerCase().startsWith("de");
  if (imports.length === 0) return null;
  return <div className="absolute right-double top-double z-50 flex max-w-full flex-col gap-single" data-semio-archive-imports="">{imports.map(({ transfer, abort }) => {
    const progress = transfer.progress;
    const replay = transfer.archiveLoad !== undefined;
    const title = de ? "Dokument wird importiert" : "Importing document";
    return <div key={transfer.id} className="flex max-w-full flex-col gap-single rounded bg-background p-double text-foreground shadow" data-semio-archive-import="">
      <p role="status">{title}: {transfer.file}</p>
      <progress aria-label={title} {...(!replay && progress?.total != null && progress.total > 0 ? { value: progress.completed, max: progress.total } : {})} />
      {progress === null ? null : <p aria-live="off">{replay ? (de ? progress.completed + " Arbeitseinheiten" : progress.completed + " work units") : progress.text}</p>}
      <button type="button" disabled={transfer.cancelling} onClick={() => abort.abort()}>{transfer.cancelling ? (de ? "Wird abgebrochen…" : "Cancelling…") : (de ? "Abbrechen" : "Cancel")}</button>
    </div>;
  })}</div>;
}
function FrameworkOsShellInner(props: FrameworkOsShellInnerProps) {`);
  result[3] = replaceOnce(result[3], `        {openingSaved ? <BrowserDocumentOpeningV1 locale={uiLocale} progress={openingProgress} onCancel={cancelOpening} /> : null}`, `        {openingSaved ? <BrowserDocumentOpeningV1 locale={uiLocale} progress={openingProgress} onCancel={cancelOpening} /> : null}
        <ArchiveImportProgressV1 documentTransfersRef={documentTransfersRef} documentTransferTasksRef={documentTransferTasksRef} taskManagerListenersRef={taskManagerListenersRef} locale={uiLocale} />`);
  const expected = ["926ab4a3307756067da01b536b8cb14a4ab5dcb9b227d2f9bec2685c7e2bc65b", "60d044e3631ab86d883f3e6ba3461cffa7e0447234e05a709eab704eb90c56a1", "2087dc520e116083273989e7eacd10fb9c37391523be6abc3bd69ea589d29d67", "0e595dcf365ca38adb6b53c5269bb40155c21332e556cd4af56706113acc5a8f"];
  for (let i = 0; i < result.length; i++) if (sha(result[i]) !== expected[i]) throw new Error(`transformed import source hash mismatch: ${files[i][0]}`);
  return result;
}
export async function sourceOverlay(copyRoot) {
  const paths = files.map(([path]) => join(copyRoot, elementsRoot, path));
  const source = await Promise.all(paths.map(path => readFile(path, "utf8")));
  return transform(source).map((code, i) => ({ path: paths[i], original: source[i], code }));
}
export function importProgressPlugin(sources) {
  const exact = new Map(sources.map(source => [normalize(source.path), source]));
  const loaded = new Set();
  return {
    name: "semio-remodel-import-progress",
    enforce: "pre",
    buildStart() { loaded.clear(); },
    transform(original, id) {
      const path = normalize(id.split("?", 1)[0]);
      const source = exact.get(path);
      if (!source) return null;
      if (original !== source.original) this.error(`pinned import source changed before transform: ${path}`);
      loaded.add(path);
      return { code: source.code, map: null };
    },
    buildEnd(error) {
      if (error === undefined && loaded.size !== exact.size) this.error(`import progress matched ${loaded.size} of ${exact.size} pinned modules`);
    },
  };
}
export async function inspect(copyRoot = join(homedir(), ".rb/pg")) {
  return (await sourceOverlay(copyRoot)).map(({ path, original, code }) => ({ path, before: sha(original), after: sha(code) }));
}
if (import.meta.main) console.log(JSON.stringify(await inspect(), null, 2));
