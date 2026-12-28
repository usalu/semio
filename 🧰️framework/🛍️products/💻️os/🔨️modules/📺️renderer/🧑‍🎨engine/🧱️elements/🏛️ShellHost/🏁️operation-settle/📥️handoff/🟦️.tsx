import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { useLayoutEffect, useState, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { Button, SharedBorderRow, SharedBorderRowCell, useShellScopeOptional } from "@semio-tech/ui-react";
import type { createOperationDocumentLoadsV1 } from "../🟦️.ts";
import { cancelOperationTaskV1, importOperationTasksV1, operationTasksSnapshotV1, subscribeOperationTasksV1 } from "../🧵️tasks/🟦️.ts";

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
    const counted = `${row.completed}${row.total === null ? "" : ` / ${row.total}`}`;
    const text = localizedLabelTextV1({ en: `Loading document: ${counted}`, de: `Dokument wird geladen: ${counted}` }, locale);
    return <SharedBorderRow key={`${row.pluginId}:${row.operation.instanceId}:${id}:${row.operation.generation}`} data-operation-handoff="" role="status" aria-live="polite">
      <SharedBorderRowCell><span id={`${id}.status`}>{row.label}: {text}</span></SharedBorderRowCell>
      <SharedBorderRowCell><Button id={`${id}.cancel`} icon="x" type="button" text={localizedLabelTextV1({ en: "Cancel", de: "Abbrechen" }, locale)} aria-describedby={`${id}.status`} disabled={row.cancelling} onClick={() => { void loads.cancel(row.pluginId, row.operation); }} /></SharedBorderRowCell>
    </SharedBorderRow>;
  })}</>;
}

/** 📷️ Keeps a running file import visible, with its cancel control, once it has run long enough to be noticed. */
export function OperationImportBand({ locale }: { readonly locale: string }) {
  const rows = importOperationTasksV1(useSyncExternalStore(subscribeOperationTasksV1, operationTasksSnapshotV1, operationTasksSnapshotV1));
  return <>{rows.map((row) => {
    const text = localizedLabelTextV1(row.cancelling ? { en: "Cancelling import", de: "Import wird abgebrochen" } : { en: "Importing", de: "Wird importiert" }, locale);
    return <SharedBorderRow key={row.id} data-semio-import-band="" role="status" aria-live="polite">
      <SharedBorderRowCell><span id={`${row.id}.band`}>{row.title}: {text}</span></SharedBorderRowCell>
      <SharedBorderRowCell><progress data-slot="progress-bar" aria-labelledby={`${row.id}.band`} /></SharedBorderRowCell>
      <SharedBorderRowCell><Button id={`${row.id}.band.cancel`} icon="x" type="button" text={localizedLabelTextV1({ en: "Cancel", de: "Abbrechen" }, locale)} aria-describedby={`${row.id}.band`} disabled={row.cancelling} onClick={() => { cancelOperationTaskV1(row.id); }} /></SharedBorderRowCell>
    </SharedBorderRow>;
  })}</>;
}
