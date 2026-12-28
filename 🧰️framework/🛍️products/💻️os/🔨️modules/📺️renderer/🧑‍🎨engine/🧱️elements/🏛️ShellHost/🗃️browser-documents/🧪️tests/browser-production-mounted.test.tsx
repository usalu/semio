import * as React from "react";
import { render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { LocalDocument } from "@semio-tech/framework/config/mutations";
import type { BrowserFolderV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { LocalDocumentsDialogV1 } from "../../🗂️local-documents/🟦️.tsx";
import { BrowserDocumentsWithActionsV1, useBrowserDocumentActionsV1 } from "../production-view.tsx";
import fixture from "./browser-production-actions.json";

const documents = fixture.documents as LocalDocument[];
const listing = [{ key:"k",path:fixture.path,documentId:"one",format:1,bytes:3,savedAtMs:0,name:"First" }];
const remove = vi.fn(async()=>true);
const folder = {list:async()=>listing,observe:()=>()=>{},remove,read:async()=>undefined,rename:async()=>{}} as unknown as BrowserFolderV1;
function Harness({locale, open, create, missing, catalog = documents, owner = fixture.owner, state = "fresh"}: {locale:string;open:(document:LocalDocument,signal:AbortSignal)=>Promise<void>;create:()=>Promise<void>;missing:()=>void;catalog?:LocalDocument[];owner?:typeof fixture.owner;state?: "fresh" | "follower"}) {
  const [dialog,setDialog] = React.useState(false);
  const actions=useBrowserDocumentActionsV1({ owner:()=>owner,path:()=>fixture.path,documents:()=>catalog,documentPath:(document)=>document.target,open,create,show:()=>setDialog(true),missing,failed:()=>{},schedule:(run)=>run() },owner);
  return <>
    <BrowserDocumentsWithActionsV1 folder={folder} path={fixture.path} appId="xlsx.editor" locale={locale} state={state} edited={false} openId={state === "follower" ? "one" : null} actions={actions} catalogCount={catalog.length} onForget={()=>{}} onExport={()=>{}} />
    {!dialog ? null : <LocalDocumentsDialogV1 documents={catalog} currentId={null} renaming={null} locale={locale} changedAt={async()=>null} onOpen={(document)=>{setDialog(false);actions.openDocument(document);}} onRename={()=>{}} onClose={()=>setDialog(false)} />}
  </>;
}

describe("browser document production controls",()=>{
  it("ShellHost uses this adapter, transfer port and shared catalog only for the browser band",()=>{
    const source=readFileSync(join(import.meta.dirname,"../../🟦️.tsx"),"utf8");
    expect(source).toContain("<BrowserDocumentsWithActionsV1");
    expect(source).toContain("const browserOpen = browserDocumentAttachmentV1(attachments)");
    expect(source).toContain("const browserPath = browserOpen?.path ??");
    expect(source).toContain("const browserProgram = browserOpen?.entry.session ?? session");
    expect(source).toContain("actions={browserDocumentActions}");
    expect(source).toContain("create: async () => { await documentTransferRef.current.newDocument(); }");
    expect(source).toContain("open: (document, signal) => openKeptFile(document, signal)");
    expect(source).toContain("show: () => documentTransferRef.current.showDocuments()");
    expect(source).toContain("if (browserOnly) browserDocumentActions.openDocument(document); else void openKeptFile");
  });
  it("an unlisted saved copy opens the catalog and warns without reloading",async()=>{
    const reload=vi.fn(),open=vi.fn(async()=>{}),create=vi.fn(async()=>{}),missing=vi.fn();vi.stubGlobal("location",{reload});
    const view=render(<Harness locale="en" open={open} create={create} missing={missing} catalog={documents.slice(1)}/>);
    try {
      await waitFor(()=>expect(view.container.querySelector('[data-semio-browser-document-action="reopen"]')).not.toBeNull());
      await userEvent.click(view.container.querySelector<HTMLElement>('[data-semio-browser-document-action="reopen"]')!);
      expect(missing).toHaveBeenCalledOnce();expect(view.container.querySelector("[data-semio-documents]")).not.toBeNull();
      expect(open).not.toHaveBeenCalled();expect(reload).not.toHaveBeenCalled();
    } finally {view.unmount();vi.unstubAllGlobals();}
  });
  it("unmount aborts an in-flight catalog opening",async()=>{
    let release=()=>{};const open=vi.fn(async(_document:LocalDocument,_signal:AbortSignal)=>await new Promise<void>((done)=>{release=done;}));
    const view=render(<Harness locale="en" open={open} create={async()=>{}} missing={()=>{}}/>);
    await waitFor(()=>expect(view.container.querySelector('[data-semio-browser-document-action="reopen"]')).not.toBeNull());
    await userEvent.click(view.container.querySelector<HTMLElement>('[data-semio-browser-document-action="reopen"]')!);
    await waitFor(()=>expect(open).toHaveBeenCalledOnce());const signal=open.mock.calls[0]![1];
    expect(signal.aborted).toBe(false);view.unmount();expect(signal.aborted).toBe(true);release();
  });
  it("retiring the owning session aborts its in-flight open",async()=>{
    let release=()=>{};const open=vi.fn(async(_document:LocalDocument,_signal:AbortSignal)=>await new Promise<void>((done)=>{release=done;}));
    const props={locale:"en",open,create:async()=>{},missing:()=>{}};
    const view=render(<Harness {...props}/>);
    await waitFor(()=>expect(view.container.querySelector('[data-semio-browser-document-action="reopen"]')).not.toBeNull());
    await userEvent.click(view.container.querySelector<HTMLElement>('[data-semio-browser-document-action="reopen"]')!);
    await waitFor(()=>expect(open).toHaveBeenCalledOnce()); const signal=open.mock.calls[0]![1];
    view.rerender(<Harness {...props} owner={{...fixture.owner,instanceId:8}}/>); await waitFor(()=>expect(signal.aborted).toBe(true));
    view.unmount();release();
  });
  for(const [locale, words] of [["en","is open in another tab"],["de","in einem anderen Tab geöffnet"]] as const) it(`keeps the open saved copy after explicit delete confirmation (${locale})`,async()=>{
    const reload=vi.fn(),open=vi.fn(async()=>{}),create=vi.fn(async()=>{}),missing=vi.fn();remove.mockClear();vi.stubGlobal("location",{reload});
    const view=render(<Harness locale={locale} open={open} create={create} missing={missing} state="follower"/>);
    try {
      await waitFor(()=>expect(view.container.querySelector('[data-semio-browser-document-action="forget"]')).not.toBeNull());
      await userEvent.click(view.container.querySelector<HTMLElement>('[data-semio-browser-document-action="forget"]')!);
      await userEvent.click(view.container.querySelector<HTMLElement>('[data-semio-browser-document-action="confirm-delete"]')!);
      expect(view.getByRole("alert").textContent).toContain(words);expect(create).not.toHaveBeenCalled();expect(open).not.toHaveBeenCalled();expect(remove).not.toHaveBeenCalled();expect(reload).not.toHaveBeenCalled();
    } finally {view.unmount();vi.unstubAllGlobals();}
  });
  for(const locale of ["en","de"]) it(`creates, shows the shared catalog and reopens without reload (${locale})`,async()=>{
    const reload=vi.fn(), open=vi.fn(async()=>{}), create=vi.fn(async()=>{}), missing=vi.fn(); vi.stubGlobal("location",{reload});
    const view=render(<Harness locale={locale} open={open} create={create} missing={missing}/>);
    try {
      const button=(name:string)=>view.container.querySelector<HTMLElement>(`[data-semio-browser-document-action="${name}"]`)!;
      await waitFor(()=>expect(button("reopen")).toBeTruthy());
      await userEvent.click(button("new")); await waitFor(()=>expect(create).toHaveBeenCalledOnce());
      await userEvent.click(button("reopen")); await waitFor(()=>expect(open).toHaveBeenCalledTimes(1));
      expect(open.mock.calls[0]?.[0]).toEqual(documents[0]); expect(open.mock.calls[0]?.[1]).toBeInstanceOf(AbortSignal);
      await userEvent.click(button("list")); expect(view.container.querySelector("[data-semio-documents]" )).not.toBeNull();
      await userEvent.click(view.container.querySelector<HTMLElement>('[data-document-open="two"]')!);
      await waitFor(()=>expect(open).toHaveBeenCalledTimes(2)); expect(open.mock.calls[1]?.[0]).toEqual(documents[1]);
      expect(missing).not.toHaveBeenCalled(); expect(reload).not.toHaveBeenCalled();
    } finally {view.unmount();vi.unstubAllGlobals();}
  });
});
