/** 🗂️ The dialog of kept documents and the name of the open one in the navigation bar. */
import { SharedBorderRow, sharedBorderlessBoxProps, Surface, useSharedBorderFrameRef, useShellScope } from "@semio-tech/ui-react";
import type { LocalDocument } from "@semio-tech/framework/config/mutations";
import { localCatalogBindingV1 } from "../🗂️local-catalog/🟦️.ts";
import { sharedBrowserFolderV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts";
import { folderDocumentChangedAtV1, hostFolderTimestampRouteV1 } from "./🕰️changed-at/🟦️.ts";
import * as React from "../../⚛️react-port/🟦️.ts";
import { DOCUMENT_TITLED_ATTRIBUTE_V1, createTabStoragePortV1, documentNameV1, documentTitleV1, lastDocumentKeyV1, lastDocumentStoresV1, localDocumentRowsV1, localDocumentTextV1, recallLastDocumentV1, rememberLastDocumentV1, startupRecallCandidateV1, watchStartupRecallV1, type LastDocumentV1 } from "./🟦️.ts";

/** 🔖️ Reopens the captured startup document while the initial owner and intent remain current. */
export function useStartupRecallV1(input: Readonly<{scope: Parameters<typeof lastDocumentStoresV1>[0]; tabOnly:boolean; owner: Readonly<{pluginId:string;appId:string;instanceId:number}> | null; ready:boolean; locked:boolean; edited:boolean; openIds:readonly string[]; documents:readonly LocalDocument[]; openFile:(document:LocalDocument,signal:AbortSignal)=>Promise<unknown>}>): void {
  const state = React.useRef<{owner:string;last:LastDocumentV1 | null; controller:AbortController; started:boolean; scheduled:boolean; replayable:boolean; ready:boolean; candidate:LocalDocument | null} | null>(null);
  if (state.current === null && input.owner !== null) {
    const {pluginId,appId,instanceId} = input.owner;
    state.current = {owner:`${pluginId}\0${appId}\0${instanceId}`,last:recallLastDocumentV1(input.tabOnly ? [createTabStoragePortV1()] : lastDocumentStoresV1(input.scope),lastDocumentKeyV1(pluginId,appId)),controller:new AbortController(),started:false,scheduled:false,replayable:false,ready:false,candidate:null};
  }
  React.useEffect(() => {
    const current = state.current;
    if (!current) return;
    if (current.replayable) {current.controller = new AbortController(); current.started = false; current.scheduled = false; current.replayable = false;}
    const stop = watchStartupRecallV1(window,current.controller);
    return () => {current.replayable = !current.controller.signal.aborted; stop();};
  }, [state.current]);
  React.useEffect(() => {
    const current = state.current, owner = input.owner;
    if (!current || current.controller.signal.aborted) return;
    if (!owner) {current.controller.abort(); return;}
    const conflictingOpen = current.started ? input.openIds.some(id => id !== current.last?.documentId) : input.openIds.length > 0;
    if (current.owner !== `${owner.pluginId}\0${owner.appId}\0${owner.instanceId}` || input.locked || input.edited || conflictingOpen) {current.controller.abort(); return;}
    const candidate = startupRecallCandidateV1(current.last,input.documents,owner.pluginId,owner.appId,{locked:false,edited:false,open:false});
    current.candidate = candidate;
    current.ready = input.ready;
    if (current.started) {if (!candidate) current.controller.abort(); return;}
    if (!input.ready || !candidate || current.scheduled) return;
    current.scheduled = true;
    const controller = current.controller;
    queueMicrotask(() => {
      if (controller.signal.aborted || current.controller !== controller) return;
      current.scheduled = false;
      if (!current.ready || !current.candidate) return;
      current.started = true;
      void input.openFile(current.candidate,controller.signal);
    });
  }, [input.owner?.pluginId,input.owner?.appId,input.owner?.instanceId,input.ready,input.locked,input.edited,input.openIds.join("\0"),input.documents]);
}

/** 🕰️ When `document` was last written, as its folder's journal records it; `null` when the server cannot say. */
export function localDocumentChangedAtV1(document: LocalDocument, signal: AbortSignal): Promise<number | null> {
  return folderDocumentChangedAtV1(localCatalogBindingV1(document).path, document.documentId, signal, {
    browserChangedAt: (key) => sharedBrowserFolderV1().changedAt(key),
    hostFolderRoutes: hostFolderTimestampRouteV1(),
    fetch: globalThis.fetch.bind(globalThis),
  });
}

/** 📋️ Opens or renames a kept document. Arrows walk the list, Enter opens, Escape leaves the rename field first and then the dialog. */
export function LocalDocumentsDialogV1(props: Readonly<{
  documents: readonly LocalDocument[];
  currentId: string | null;
  renaming: string | null;
  request?: unknown;
  locale: string;
  onOpen(document: LocalDocument): void;
  onRename(documentId: string, name: string): void;
  onClose(): void;
  changedAt?(document: LocalDocument, signal: AbortSignal): Promise<number | null>;
}>): React.ReactElement {
  const frameRef = useSharedBorderFrameRef<HTMLDivElement>();
  const listRef = React.useRef<HTMLUListElement>(null);
  const closeRef = React.useRef<HTMLButtonElement>(null);
  const titleId = React.useId();
  const [renaming, setRenaming] = React.useState(props.renaming);
  const returnTo = React.useRef<string | null>(null);
  const [invalid, setInvalid] = React.useState(false);
  React.useEffect(() => {
    if (props.renaming !== null) setRenaming(props.renaming);
  }, [props.renaming, props.request]);
  const text = (key: Parameters<typeof localDocumentTextV1>[0], value?: string) => localDocumentTextV1(key, props.locale, value);
  const [changed, setChanged] = React.useState<ReadonlyMap<string, number>>(new Map());
  const changedAt = props.changedAt ?? localDocumentChangedAtV1;
  React.useEffect(() => {
    const abort = new AbortController();
    for (const kept of props.documents) {
      void changedAt(kept, abort.signal).then(
        (at) => { if (at !== null && !abort.signal.aborted) setChanged((known) => new Map(known).set(kept.documentId, at)); },
        () => undefined,
      );
    }
    return () => abort.abort();
  }, [props.documents, changedAt]);
  const rows = localDocumentRowsV1(props.documents, props.locale, changed);
  React.useEffect(() => {
    const opener = document.activeElement as HTMLElement | null;
    return () => opener?.focus?.();
  }, []);
  React.useEffect(() => {
    setInvalid(false);
    if (renaming !== null) {
      returnTo.current = renaming;
      return;
    }
    const buttons = Array.from(listRef.current?.querySelectorAll<HTMLButtonElement>("[data-document-open]") ?? []);
    (buttons.find(button => button.dataset.documentOpen === returnTo.current) ?? buttons[0] ?? closeRef.current)?.focus();
  }, [renaming]);
  const onKeyDown = (event: React.KeyboardEvent): void => {
    event.stopPropagation();
    if (event.key === "Escape") {
      event.preventDefault();
      if (renaming === null) props.onClose();
      else setRenaming(null);
      return;
    }
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    const buttons = [...(listRef.current?.querySelectorAll<HTMLElement>("[data-document-open]") ?? [])];
    const at = buttons.indexOf(event.target as HTMLElement);
    if (at < 0) return;
    event.preventDefault();
    buttons[(at + (event.key === "ArrowDown" ? 1 : buttons.length - 1)) % buttons.length]?.focus();
  };
  const submit = (event: React.FormEvent<HTMLFormElement>, documentId: string): void => {
    event.preventDefault();
    const name = documentNameV1(String(new FormData(event.currentTarget).get("name") ?? ""));
    setInvalid(name === null);
    if (name === null) return;
    props.onRename(documentId, name);
    setRenaming(null);
  };
  return (
    <Surface overlay level="dialog" fill="glass" ref={frameRef} role="dialog" aria-modal="true" aria-labelledby={titleId} data-semio-documents="" data-shared-border-frame="" data-shared-border-edges="top right bottom left" onKeyDown={onKeyDown} className="pointer-events-auto absolute left-1/2 top-1/4 z-50 flex max-h-[60vh] w-[min(32rem,90vw)] -translate-x-1/2 flex-col text-sm">
      <h2 id={titleId} className="m-0 shrink-0 p-double font-semibold">{text("title")}</h2>
      {rows.length === 0 ? <p className="px-double pb-double">{text("empty")}</p> : null}
      <div className="flex min-h-0 flex-col">
        <SharedBorderRow as="ul" ref={listRef} orientation="vertical" scrollable edges={["top"]} aria-labelledby={titleId} className="m-0 list-none p-0">
          {rows.map(({ document: kept, time, since }) => (
            <SharedBorderRow as="li" framed={false} key={kept.documentId} data-shared-border-cell="">
              {renaming === kept.documentId ? (
                <form data-shared-border-cell="" className="min-w-0 flex-1" onSubmit={(event) => submit(event, kept.documentId)}>
                  <SharedBorderRow framed={false} wrap>
                    <input data-shared-border-cell="" name="name" autoFocus defaultValue={kept.name} aria-label={text("newName")} aria-invalid={invalid} className="min-h-medium min-w-0 flex-1 border-0 px-single focus-visible:-outline-offset-2" onFocus={(event) => event.currentTarget.select()} />
                    <button type="submit" data-shared-border-cell="" className="min-h-medium px-single pointer-coarse:min-h-11 hover:bg-muted focus-visible:-outline-offset-2">{text("apply")}</button>
                    {invalid ? <span data-shared-border-cell="" className="basis-full px-single py-1" role="alert">{text("invalid")}</span> : null}
                  </SharedBorderRow>
                </form>
              ) : (
                <>
                  <button type="button" data-shared-border-cell="" data-document-open={kept.documentId} aria-current={props.currentId === kept.documentId ? "true" : undefined} className="flex min-h-medium min-w-0 flex-1 flex-col items-start px-single py-single text-left pointer-coarse:min-h-11 hover:bg-muted focus-visible:-outline-offset-2" onClick={() => props.onOpen(kept)}>
                    <span className="max-w-full truncate font-semibold">{kept.name}</span>
                    <span className="text-xs">{text(since, time)}{props.currentId === kept.documentId ? ` · ${text("current")}` : ""}</span>
                  </button>
                  <button type="button" data-shared-border-cell="" aria-label={text("rename", kept.name)} className="min-h-medium px-single pointer-coarse:min-h-11 hover:bg-muted focus-visible:-outline-offset-2" onClick={() => setRenaming(kept.documentId)}>{text("apply")}</button>
                </>
              )}
            </SharedBorderRow>
          ))}
        </SharedBorderRow>
      </div>
      <SharedBorderRow edges={["top"]} className="shrink-0">
        <button data-shared-border-cell="" type="button" ref={closeRef} className="min-h-medium flex-1 px-double py-single pointer-coarse:min-h-11" onClick={props.onClose}>{text("close")}</button>
      </SharedBorderRow>
    </Surface>
  );
}

/** 🏷️ The open document's name, a button that renames it. */
export function CurrentDocumentNameV1(props: Readonly<{ name: string; locale: string; onRename(): void }>): React.ReactElement {
  return (
    <button type="button" {...sharedBorderlessBoxProps} data-semio-document-name="" title={localDocumentTextV1("rename", props.locale, props.name)} aria-label={`${props.name}, ${localDocumentTextV1("apply", props.locale)}`} className="min-h-6 min-w-6 max-w-[16rem] truncate px-single pointer-coarse:min-h-11 pointer-coarse:min-w-11" onClick={props.onRename}>
      {props.name}
    </button>
  );
}

/** 🪧️ Keeps the page title naming the open document, after the app's title or, where the app states none, the page's own. */
export function useDocumentTitleV1(ownsPage: boolean, base: string | undefined, name: string | null): void {
  const pageTitle = React.useRef<string | null>(null);
  React.useEffect(() => {
    if (!ownsPage) return;
    pageTitle.current ??= document.title;
    const shown = base || pageTitle.current;
    if (shown) document.title = documentTitleV1(name, shown);
    document.documentElement.toggleAttribute(DOCUMENT_TITLED_ATTRIBUTE_V1, Boolean(shown && name));
    return () => { document.documentElement.removeAttribute(DOCUMENT_TITLED_ATTRIBUTE_V1); };
  }, [ownsPage, base, name]);
}

/** 🔖️ Keeps naming the open document and current window for the next load of the page, and makes that window current again when the document is back. */
export function useLastDocumentV1(open: Readonly<{ pluginId: string; appId: string; documentId: string; path: string }> | null, windowId: string | null, focusWindow: (windowId: string) => void): void {
  const scope = useShellScope();
  const restored = React.useRef(false);
  React.useEffect(() => {
    if (open === null) return;
    const stores = lastDocumentStoresV1(scope);
    const key = lastDocumentKeyV1(open.pluginId, open.appId);
    if (!restored.current) {
      restored.current = true;
      const last = recallLastDocumentV1(stores, key);
      if (last?.documentId === open.documentId && last.windowId !== null && last.windowId !== windowId) return focusWindow(last.windowId);
    }
    rememberLastDocumentV1(stores, key, { documentId: open.documentId, path: open.path, windowId });
  }, [open?.pluginId, open?.appId, open?.documentId, open?.path, windowId]);
}
