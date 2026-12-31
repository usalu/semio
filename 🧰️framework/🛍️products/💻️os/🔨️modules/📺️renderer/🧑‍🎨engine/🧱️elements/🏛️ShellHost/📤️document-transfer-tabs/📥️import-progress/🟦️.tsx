/** 📥️ The existing archive import task, visible while the old document remains on screen. */
import * as React from "../../../⚛️react-port/🟦️.ts";
import type { TaskManagerDocumentTransferV1, TaskManagerTaskV1 } from "../../../🧵️TaskManager/🟦️.tsx";

type Entry = { readonly transfer: TaskManagerDocumentTransferV1; readonly abort: AbortController };
type Ref<T> = { readonly current: T };

/** ⏳️ Shows actual transfer or replay activity and cancels its owning task. */
export function ArchiveImportProgressV1({ entries, tasks, listeners, locale }: Readonly<{ entries: Ref<Map<string, Entry>>; tasks: Ref<readonly TaskManagerTaskV1[]>; listeners: Ref<Set<() => void>>; locale: string }>): React.ReactElement | null {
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
      {progress === null ? null : <p aria-live="off">{replay ? (de ? `${progress.completed} Arbeitseinheiten` : `${progress.completed} work units`) : progress.text}</p>}
      <button type="button" disabled={transfer.cancelling} onClick={() => abort.abort()}>{transfer.cancelling ? (de ? "Wird abgebrochen…" : "Cancelling…") : (de ? "Abbrechen" : "Cancel")}</button>
    </div>;
  })}</div>;
}
