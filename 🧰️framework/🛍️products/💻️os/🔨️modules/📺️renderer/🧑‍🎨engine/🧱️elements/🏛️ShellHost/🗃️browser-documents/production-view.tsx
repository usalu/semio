/** 🪟 Browser document controls bound to the shell's retained transfer actions. */
import * as React from "../../⚛️react-port/🟦️.ts";
import { BrowserDocumentsV1, type BrowserDocumentsProps } from "./🟦️.tsx";
import { createBrowserDocumentActionsV1, type BrowserDocumentActionPortsV1, type BrowserDocumentOwnerV1 } from "./production-actions.ts";

/** 🧭 Keeps transfer callbacks current and retires outstanding work with its owning session. */
export function useBrowserDocumentActionsV1(ports: BrowserDocumentActionPortsV1, owner: BrowserDocumentOwnerV1 | null) {
  const current = React.useRef(ports);
  current.current = ports;
  const actions = React.useMemo(() => createBrowserDocumentActionsV1({
    owner: () => current.current.owner(), path: () => current.current.path(), documents: () => current.current.documents(),
    documentPath: (document) => current.current.documentPath(document), open: (document, signal) => current.current.open(document, signal),
    create: (signal) => current.current.create(signal), show: () => current.current.show(), missing: () => current.current.missing(),
    failed: (error) => current.current.failed(error), schedule: (run) => current.current.schedule(run),
    get remember() { return current.current.remember; },
  }), []);
  const path = ports.path();
  React.useLayoutEffect(() => { actions.activate(); return () => actions.retire(); }, [actions, owner?.pluginId, owner?.appId, owner?.instanceId, path]);
  return actions;
}

type Actions = ReturnType<typeof createBrowserDocumentActionsV1>;

/** 📚 Connects the visible browser band to the shared catalog and real document operations. */
export function BrowserDocumentsWithActionsV1({ actions, catalogCount, ...props }: Omit<BrowserDocumentsProps, "catalog" | "onOpen" | "onNew"> & Readonly<{ actions: Actions; catalogCount: number }>): React.ReactElement | null {
  return <BrowserDocumentsV1 {...props} catalog={catalogCount === 0 ? undefined : { count: catalogCount, show: actions.show }} onOpen={actions.openRecent} onNew={actions.create} />;
}
