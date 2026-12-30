import { afterEach, expect, it, vi } from "vitest";
import { supersedeGateV1 } from "../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { buildScopeState } from "../📤️document-transfer-tabs/🔶️scope/🟦️.tsx";

vi.mock("../🔐️identity-binding/🟦️.ts", async (importOriginal) => {
  const bindings = await importOriginal<typeof import("../🔐️identity-binding/🟦️.ts")>();
  return {
    ...bindings,
    readViteSEnv: (name: Parameters<typeof bindings.readViteSEnv>[0]) => name === "VITE_S_BROWSER_STORE" ? process.env[name] : bindings.readViteSEnv(name),
  };
});

afterEach(() => vi.unstubAllEnvs());

function setup(busy: boolean, library = false) {
  vi.stubEnv("VITE_S_BROWSER_STORE", library ? "1" : "0");
  const document = { documentId: "kept-raster", name: "Raster" };
  const publishNotice = vi.fn();
  const openKeptDocumentRef = { current: async (_id: string) => false };
  const sessionRef = { current: null };
  const documentTransferFlightRef = { current: busy };
  const documentTransfersRef = { current: new Map() };
  const openBrowser = vi.fn(async () => true);
  buildScopeState({
    core: {
      scope: { ownsPage: false }, sessionRef, openKeptDocumentRef, documentTransferFlightRef, documentTransfersRef,
      documentTransferTasksRef: { current: [] }, taskManagerListenersRef: { current: new Set() },
      persistProgramDocumentRef: { current: null }, programRetirementsInFlightRef: { current: new Set() },
      showTransientNoticeRef: { current: publishNotice }, uiLocaleRef: { current: "en" },
      localCatalogRef: { current: { documents: [document] } },
      documents: { openCreatedBrowserDocumentV1: openBrowser },
    } as unknown as Parameters<typeof buildScopeState>[0]["core"],
    currentOwner: () => true,
  });
  const gate = supersedeGateV1(sessionRef);
  gate.connect({ capture: () => null });
  return { document, gate, documentTransfersRef, documentTransferFlightRef, openKeptDocumentRef, openBrowser, publishNotice };
}

it("reports busy kept Raster as refused through the production open route", async () => {
  const view = setup(true);
  expect(await view.openKeptDocumentRef.current(view.document.documentId)).toBe(false);
  expect(view.publishNotice).toHaveBeenCalledOnce();
  expect(view.openBrowser).not.toHaveBeenCalled();
  expect(view.documentTransferFlightRef.current).toBe(true);
  expect(view.documentTransfersRef.current.size).toBe(0);
});

it("reports a declined kept Raster replacement without starting any transfer", async () => {
  const view = setup(false);
  view.gate.connect({ capture: () => { throw new Error("owner-retired"); } });
  expect(await view.openKeptDocumentRef.current(view.document.documentId)).toBe(false);
  expect(view.publishNotice).not.toHaveBeenCalled();
  expect(view.documentTransfersRef.current.size).toBe(0);
});

it("preserves browser document fallback when the catalog has no matching kept entry", async () => {
  const view = setup(false);
  expect(await view.openKeptDocumentRef.current("browser")).toBe(true);
  expect(view.openBrowser).toHaveBeenCalledWith("browser");
});


it("opens the browser-owned document even when the folder catalog lists the same ID", async () => {
  const view = setup(false, true);
  expect(await view.openKeptDocumentRef.current(view.document.documentId)).toBe(true);
  expect(view.openBrowser).toHaveBeenCalledExactlyOnceWith(view.document.documentId);
  expect(view.publishNotice).not.toHaveBeenCalled();
  expect(view.documentTransfersRef.current.size).toBe(0);
});
