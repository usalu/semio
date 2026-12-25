import * as React from "react";
import type { CanvasOriginalPort } from "../../📐️Canvas2dHost/📦️original-port/🟦️.ts";
import { workerCanvasOriginalPort } from "../🧵️backbone-worker/🖼️canvas-original/🟦️.ts";
import { localDocumentOriginals } from "../../🛠️ShellHelpers/🗄️document-originals/🟦️.ts";
import type { OpenDocumentSession } from "../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";

/** 🖼️ The stored originals of the document the session of `instanceId` shows: read through its hub worker, else out of this
 * browser's own store. */
export function useCanvasOriginalPortV1(
  workerRef: { readonly current: Worker | null },
  sessionsRef: { readonly current: ReadonlyMap<string, OpenDocumentSession> },
  instanceId: number | undefined,
): CanvasOriginalPort {
  const entry = instanceId === undefined ? undefined : [...sessionsRef.current.values()].find((open) => open.session.instanceId === instanceId);
  const worker = workerRef.current;
  return React.useMemo(() => entry?.scope && worker
    ? workerCanvasOriginalPort(worker, { spaceId: entry.scope.spaceId, documentId: entry.documentId, clientInstanceId: entry.clientInstanceId }, () => workerRef.current === worker && [...sessionsRef.current.values()].includes(entry))
    : localDocumentOriginals().portFor(entry?.documentId), [worker, entry, workerRef, sessionsRef]);
}
