import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { useLayoutEffect, useRef, useState, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { Button, SharedBorderRow, SharedBorderRowCell, useShellScopeOptional } from "@semio-tech/ui-react";
import type { createOperationDocumentLoadsV1 } from "../🟦️.ts";
import type { TaskManagerTaskV1 } from "../../../🧵️TaskManager/🟦️.tsx";
import { cancelFileIntakeV1, fileIntakeSnapshotV1, subscribeFileIntakeV1, type FileIntakeRowV1 } from "./intake.ts";
import { cancelScopedOperationTaskV1, importOperationTasksV1, scopedOperationTasksSnapshotV1, subscribeOperationTasksV1, type OperationTaskV1 } from "../🧵️tasks/🟦️.ts";

type Loads = ReturnType<typeof createOperationDocumentLoadsV1>;

/** 📥️ Keeps the handed-off operation cancellable until its actual archive owner settles. */
export function OperationDocumentLoadBand({ loads, locale }: { readonly loads: Loads; readonly locale: string }) {
  const rows = useSyncExternalStore(loads.subscribe, loads.snapshot, loads.snapshot);
  const scope = useShellScopeOptional();
  const [guestIds, setGuestIds] = useState<ReadonlySet<string>>(() => new Set());
  const watched = JSON.stringify(rows.map((row) => ({ key: JSON.stringify([row.pluginId, row.operation.instanceId, row.operation.operation.toString(), row.operation.generation.toString()]), plugin: row.pluginId, instance: String(row.operation.instanceId), id: `framework.operation.${row.operation.operation.toString(16).padStart(16, "0")}.cancel` })));
  useLayoutEffect(() => {
    const root = scope?.rootRef.current;
    const entries: { key: string; plugin: string; instance: string; id: string }[] = JSON.parse(watched);
    if (!root || entries.length === 0) { setGuestIds((previous) => previous.size === 0 ? previous : new Set()); return; }
    const selector = [...new Set(entries.map((entry) => `[id="${entry.id}"]`))].join(",");
    const update = () => {
      const found = new Set<string>();
      for (const element of root.querySelectorAll(selector)) {
        if (element.closest("[data-operation-handoff]")) continue;
        const owner = element.closest<HTMLElement>("[data-surface-plugin-id][data-surface-session-instance-id]");
        if (!owner) continue;
        for (const entry of entries) if (element.id === entry.id && owner.dataset.surfacePluginId === entry.plugin && owner.dataset.surfaceSessionInstanceId === entry.instance) found.add(entry.key);
      }
      setGuestIds((previous) => previous.size === found.size && [...found].every((id) => previous.has(id)) ? previous : found);
    };
    const relevant = (node: Node) => node instanceof Element && !node.closest("[data-operation-handoff]") && (node.matches(selector) || node.querySelector(selector) !== null);
    update();
    const observer = new MutationObserver((records) => { if (records.some((record) => [...record.addedNodes, ...record.removedNodes].some(relevant))) update(); });
    observer.observe(root, { childList: true, subtree: true });
    return () => observer.disconnect();
  }, [scope, watched]);
  return <>{rows.map((row) => {
    const id = `framework.operation.${row.operation.operation.toString(16).padStart(16, "0")}`;
    if (guestIds.has(JSON.stringify([row.pluginId, row.operation.instanceId, row.operation.operation.toString(), row.operation.generation.toString()]))) return null;
    return <DocumentLoadRow key={`${row.pluginId}:${row.operation.instanceId}:${id}:${row.operation.generation}`} row={row} loads={loads} locale={locale} />;
  })}</>;
}

function useRetiringRowFocusV1() {
  const frame = useRef<HTMLElement | null>(null);
  const previous = useRef<HTMLElement | null>(null);
  useLayoutEffect(() => {
    const element = frame.current;
    return () => {
      const target = previous.current;
      const shell = element?.closest("[data-shell-id]");
      if (element && shell && element.contains(document.activeElement) && target?.isConnected && !target.matches(":disabled") && target.closest("[data-shell-id]") === shell) target.focus();
    };
  }, []);
  return { frame, remember: (target: EventTarget | null) => { if (target instanceof HTMLElement && !frame.current?.contains(target)) previous.current = target; } };
}

function DocumentLoadRow({ row, loads, locale }: { readonly row: ReturnType<Loads["snapshot"]>[number]; readonly loads: Loads; readonly locale: string }) {
  const { frame, remember } = useRetiringRowFocusV1();
  const id = `framework.operation.${row.operation.operation.toString(16).padStart(16, "0")}`;
  const counted = `${row.completed}${row.total === null ? "" : ` / ${row.total}`}`;
  const text = localizedLabelTextV1({ en: `Loading document: ${counted}`, de: `Dokument wird geladen: ${counted}` }, locale);
  return <SharedBorderRow ref={frame} data-operation-handoff="" role="status" aria-live="polite" onFocusCapture={(event) => { remember(event.relatedTarget); }}>
    <SharedBorderRowCell><span id={`${id}.status`}>{row.label}: {text}</span></SharedBorderRowCell>
    <SharedBorderRowCell><Button id={`${id}.cancel`} icon="x" type="button" text={localizedLabelTextV1({ en: "Cancel", de: "Abbrechen" }, locale)} aria-describedby={`${id}.status`} aria-disabled={row.cancelling} onClick={() => { if (!row.cancelling) void loads.cancel(row.pluginId, row.operation); }} /></SharedBorderRowCell>
  </SharedBorderRow>;
}

function FileIntakeBand({ row, locale, owner }: { readonly row: FileIntakeRowV1; readonly locale: string; readonly owner: object }) {
  const { frame, remember } = useRetiringRowFocusV1();
  const count = row.total === null ? "" : ` ${row.completed} / ${row.total}`;
  const files = row.completed === 1 ? { en: "1 file found", de: "1 Datei gefunden" } : { en: `${row.completed} files found`, de: `${row.completed} Dateien gefunden` };
  const labels = {
    discovering: { en: `Scanning folder (${files.en})`, de: `Ordner wird durchsucht (${files.de})` },
    reading: { en: `Preparing files: bytes read${count}`, de: `Dateien werden vorbereitet: gelesene Bytes${count}` },
    preparing: { en: "Preparing file contents", de: "Dateiinhalt wird vorbereitet" },
    encoding: { en: `Encoding file: ${count.trim()} bytes`, de: `Datei wird kodiert: ${count.trim()} Bytes` },
  };
  const text = localizedLabelTextV1(row.cancelling ? { en: "Cancelling file preparation", de: "Dateivorbereitung wird abgebrochen" } : labels[row.phase], locale);
  const id = `file-intake.${row.id}`;
  return <SharedBorderRow ref={frame} data-semio-file-intake-band="" role="status" aria-live="polite" onFocusCapture={(event) => { remember(event.relatedTarget); }}>
    <SharedBorderRowCell><span id={id}>{row.title}: {text}</span></SharedBorderRowCell>
    <SharedBorderRowCell><progress data-slot="progress-bar" aria-labelledby={id} {...(row.total !== null && row.total > 0 ? { value: row.completed, max: row.total } : {})} /></SharedBorderRowCell>
    <SharedBorderRowCell><Button id={`${id}.cancel`} icon="x" type="button" text={localizedLabelTextV1({ en: "Cancel", de: "Abbrechen" }, locale)} aria-describedby={id} aria-disabled={row.cancelling} onClick={() => { if (!row.cancelling) cancelFileIntakeV1(owner, row.id); }} /></SharedBorderRowCell>
  </SharedBorderRow>;
}

/** 📷️ Keeps a running file import visible, with its cancel control, once it has run long enough to be noticed. */
export function OperationImportBand({ locale, owner }: { readonly locale: string; readonly owner: object }) {
  const rows = importOperationTasksV1(useSyncExternalStore(subscribeOperationTasksV1, () => scopedOperationTasksSnapshotV1(owner), () => scopedOperationTasksSnapshotV1(owner)));
  const intake = useSyncExternalStore((listener) => subscribeFileIntakeV1(owner, listener), () => fileIntakeSnapshotV1(owner), () => fileIntakeSnapshotV1(owner));
  return <>{intake.map((row) => <FileIntakeBand key={row.id} row={row} locale={locale} owner={owner} />)}{rows.map((row) => <GuestImportBand key={row.id} row={row} locale={locale} owner={owner} />)}</>;
}

export type DocumentExportBandSource = Readonly<{
  subscribe: (listener: () => void) => () => void;
  snapshot: () => readonly TaskManagerTaskV1[];
  cancel: (task: TaskManagerTaskV1) => void;
}>;

/** 📤️ Shows the current shell's export tasks and their existing cancellation controls. */
export function DocumentExportBands({ source, locale }: { readonly source: DocumentExportBandSource; readonly locale: string }) {
  const rows = useSyncExternalStore(source.subscribe, source.snapshot, source.snapshot);
  return <>{rows.filter((row) => row.lane === "documentExport").map((row) => <DocumentExportBand key={row.id} row={row} locale={locale} cancel={source.cancel} />)}</>;
}

function DocumentExportBand({ row, locale, cancel }: { readonly row: TaskManagerTaskV1; readonly locale: string; readonly cancel: (row: TaskManagerTaskV1) => void }) {
  const { frame, remember } = useRetiringRowFocusV1();
  const cancelling = row.state === "cancelling";
  const label = localizedLabelTextV1(cancelling ? { en: "Cancelling export", de: "Export wird abgebrochen" } : { en: "Preparing export", de: "Export wird vorbereitet" }, locale);
  const id = `${row.id}.band`;
  const total = row.progress?.total;
  return <SharedBorderRow ref={frame} data-semio-document-export-band="" role="status" aria-live="polite" onFocusCapture={(event) => { remember(event.relatedTarget); }}>
    <SharedBorderRowCell><span id={id}>{row.title}: {label}</span></SharedBorderRowCell>
    <SharedBorderRowCell><progress data-slot="progress-bar" aria-labelledby={id} aria-valuetext={row.progress?.text} {...(typeof total === "number" && total > 0 ? { value: row.progress?.completed, max: total } : {})} /></SharedBorderRowCell>
    <SharedBorderRowCell><Button id={`${id}.cancel`} icon="x" type="button" text={localizedLabelTextV1({ en: "Cancel", de: "Abbrechen" }, locale)} aria-describedby={id} aria-disabled={cancelling} onClick={() => { if (!cancelling) cancel(row); }} /></SharedBorderRowCell>
  </SharedBorderRow>;
}

function GuestImportBand({ row, locale, owner }: { readonly row: OperationTaskV1; readonly locale: string; readonly owner: object }) {
  const { frame, remember } = useRetiringRowFocusV1();
  const text = localizedLabelTextV1(row.cancelling ? { en: "Cancelling import", de: "Import wird abgebrochen" } : { en: "Importing", de: "Wird importiert" }, locale);
  return <SharedBorderRow ref={frame} data-semio-import-band="" role="status" aria-live="polite" onFocusCapture={(event) => { remember(event.relatedTarget); }}>
    <SharedBorderRowCell><span id={`${row.id}.band`}>{row.title}: {text}</span></SharedBorderRowCell>
    <SharedBorderRowCell><progress data-slot="progress-bar" aria-labelledby={`${row.id}.band`} /></SharedBorderRowCell>
    <SharedBorderRowCell><Button id={`${row.id}.band.cancel`} icon="x" type="button" text={localizedLabelTextV1({ en: "Cancel", de: "Abbrechen" }, locale)} aria-describedby={`${row.id}.band`} aria-disabled={row.cancelling} onClick={() => { if (!row.cancelling) cancelScopedOperationTaskV1(owner, row.id); }} /></SharedBorderRowCell>
  </SharedBorderRow>;
}
