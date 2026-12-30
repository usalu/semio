/** 🗂️ Kept documents are listed newest first with their time, open and rename by keyboard, and name the page, in both languages. */
import surfaceRows from "../../../../../🧪️tests/🎞️editor-feedback/surface-rows.json";
import { cleanup, render } from "@testing-library/react";
import { useShellKeydown } from "@semio-tech/ui-react";
import { keyboardEventMatchesChord } from "../../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import userEvent from "@testing-library/user-event";
import Ajv2020 from "ajv/dist/2020";
import * as React from "react";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { afterEach, expect, it, vi } from "vitest";
import { autosaveReleaseV1, commitFocusedFieldV1, documentNameV1, documentTitleV1, freeDocumentNameV1, lastDocumentKeyV1, lastDocumentStoresV1, LOCAL_DOCUMENT_COMMANDS_V1, localDocumentRowsV1, recallLastDocumentV1, ReleasedDocumentsV1, rememberLastDocumentV1 } from "../../🟦️.ts";
import { CurrentDocumentNameV1, LocalDocumentsDialogV1, useDocumentTitleV1 } from "../../🟦️.tsx";
import { createShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import { ShellSiteNavigation } from "../../../../🧭️SiteNavigation/🟦️.tsx";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "../../🧫️fixtures/🔣️.json";

afterEach(cleanup);

const kept = (documentId: string, name: string, admittedAtMs: number) => ({ documentId, name, admittedAtMs, schema: "s", storage: "folder" as const, target: `/d/${documentId}`, surface: { pluginId: "p", appId: "p.editor" } });
const documents = [kept("a", "House", 1_000), kept("b", "School", 2_000)];

const dialog = (locale: "en" | "de", renaming: string | null = null) => {
  const spies = { onOpen: vi.fn(), onRename: vi.fn(), onClose: vi.fn() };
  return { ...spies, view: render(<LocalDocumentsDialogV1 documents={documents} currentId="a" renaming={renaming} locale={locale} {...spies} />) };
};

it("declares its commands and texts in both languages", () => {
  expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
  expect(new Set(Object.values(LOCAL_DOCUMENT_COMMANDS_V1).map((command) => command.chord)).size).toBe(3);
});

it("orders by time, skips documents nothing can open and formats like the platform", () => {
  const rows = localDocumentRowsV1([...documents, { ...kept("c", "Raw", 3_000), surface: undefined }], "de");
  expect(rows.map((row) => row.document.name)).toEqual(["School", "House"]);
  expect(rows[0]!.time).toBe(new Intl.DateTimeFormat("de", { dateStyle: "medium", timeStyle: "short" }).format(2_000));
});

it("numbers new names, refuses unusable ones and titles the page", () => {
  expect(freeDocumentNameV1("Untitled", [])).toBe("Untitled");
  expect(freeDocumentNameV1("Untitled", [{ name: "Untitled" }, { name: "Untitled 2" }])).toBe("Untitled 3");
  expect([documentNameV1("  Hall  "), documentNameV1("  "), documentNameV1("a\nb"), documentNameV1("ü".repeat(129))]).toEqual(["Hall", null, null, null]);
  expect([documentTitleV1("Hall", "BIM"), documentTitleV1(null, "BIM")]).toEqual(["Hall — BIM", "BIM"]);
});

it("walks, opens and leaves the list by keyboard", async () => {
  const user = userEvent.setup();
  const { view, onOpen, onClose } = dialog("en");
  expect(view.getByRole("dialog", { name: "Documents on this device" })).toBeTruthy();
  expect(view.getByRole("list").getAttribute("data-shared-border-scroll")).toBe(surfaceRows.documents.axis);
  for (const row of view.getAllByRole("listitem")) expect(row.querySelectorAll(":scope > [data-shared-border-cell]")).toHaveLength(surfaceRows.documents.actions);
  expect(document.activeElement?.textContent).toContain("School");
  await user.keyboard("{ArrowDown}");
  expect(document.activeElement?.getAttribute("aria-current")).toBe("true");
  await user.keyboard("{Enter}");
  expect(onOpen).toHaveBeenCalledWith(documents[0]);
  await user.keyboard("{Escape}");
  expect(onClose).toHaveBeenCalledOnce();
});

it("renames in place, keeping the dialog open on Escape and on an empty name", async () => {
  const user = userEvent.setup();
  const { view, onRename, onClose } = dialog("de");
  await user.click(view.getByRole("button", { name: "House umbenennen" }));
  await user.keyboard("{Escape}");
  expect(view.queryByRole("textbox")).toBeNull();
  expect(document.activeElement?.getAttribute("data-document-open")).toBe(surfaceRows.documents.rename);
  expect(onClose).not.toHaveBeenCalled();
  await user.click(view.getByRole("button", { name: "House umbenennen" }));
  await user.keyboard(" {Enter}");
  expect(view.getByRole("alert")).toBeTruthy();
  await user.clear(view.getByRole("textbox", { name: "Neuer Name" }));
  await user.keyboard("Halle{Enter}");
  expect(onRename).toHaveBeenCalledWith("a", "Halle");
});

it("renames when asked again while the list is already open, also after the field was left", async () => {
  const user = userEvent.setup();
  const spies = { onOpen: vi.fn(), onRename: vi.fn(), onClose: vi.fn() };
  const list = (renaming: string | null, request: object) => <LocalDocumentsDialogV1 documents={documents} currentId="a" renaming={renaming} request={request} locale="en" {...spies} />;
  const view = render(list(null, {}));
  expect(view.queryByRole("textbox")).toBeNull();
  view.rerender(list("a", {}));
  expect(document.activeElement).toBe(view.getByRole("textbox", { name: "New name" }));
  await user.keyboard("{Escape}");
  expect(view.queryByRole("textbox")).toBeNull();
  view.rerender(list("a", {}));
  expect(view.getByRole("textbox", { name: "New name" })).toBeTruthy();
  expect(spies.onClose).not.toHaveBeenCalled();
});

it("offers the open document's name as the way to rename it", async () => {
  const onRename = vi.fn();
  const view = render(<CurrentDocumentNameV1 name="House" locale="en" onRename={onRename} />);
  await userEvent.setup().click(view.getByRole("button", { name: "House, Rename" }));
  expect(onRename).toHaveBeenCalledOnce();
});

it("shows when a document was last changed and sorts by it", async () => {
  const changedAt = vi.fn(async (entry: { documentId: string }) => (entry.documentId === "a" ? 90_000_000 : null));
  const view = render(<LocalDocumentsDialogV1 documents={documents} currentId={null} renaming={null} locale="de" changedAt={changedAt} onOpen={vi.fn()} onRename={vi.fn()} onClose={vi.fn()} />);
  await view.findByText(/^Geändert /);
  expect([...view.container.querySelectorAll("[data-document-open] span:first-child")].map((entry) => entry.textContent)).toEqual(["House", "School"]);
  expect(view.getByText(/^Gespeichert seit /)).toBeTruthy();
});

it("commits a focused field by leaving it, and returns to it", () => {
  const field = document.body.appendChild(document.createElement("input"));
  const left = vi.fn();
  field.addEventListener("blur", left);
  field.focus();
  commitFocusedFieldV1(document.activeElement);
  expect(left).toHaveBeenCalledOnce();
  expect(document.activeElement).toBe(field);
  field.remove();
});

it("takes the document chords from a text field that keeps every other key, and never leaves them to the browser", async () => {
  const run = vi.fn();
  const root = document.body.appendChild(document.createElement("div"));
  const Shell = (): React.ReactElement => {
    useShellKeydown({ current: root }, (event) => {
      if (!keyboardEventMatchesChord(event, LOCAL_DOCUMENT_COMMANDS_V1.save.chord)) return;
      event.preventDefault();
      event.stopPropagation();
      run((event.target as HTMLInputElement).value);
    }, "reserved");
    return <input aria-label="field" onKeyDown={(event) => event.stopPropagation()} />;
  };
  const view = render(<Shell />, { container: root });
  view.rerender(<Shell />);
  await userEvent.setup().type(view.getByRole("textbox"), "12");
  const chord = new KeyboardEvent("keydown", { key: "s", code: "KeyS", ctrlKey: true, metaKey: /Mac/u.test(navigator.platform), bubbles: true, cancelable: true });
  view.getByRole("textbox").dispatchEvent(chord);
  expect(run).toHaveBeenCalledWith("12");
  expect(chord.defaultPrevented).toBe(true);
  root.remove();
});

it("remembers the open document per tab and falls back to the one used last on the device", () => {
  const tab = createMemoryStoragePort(), device = createMemoryStoragePort(), key = lastDocumentKeyV1("p", "a");
  const house = { documentId: "a", path: "/d/a", windowId: "plan" }, school = { documentId: "b", path: "/d/b", windowId: null };
  expect(recallLastDocumentV1([tab, device], key)).toBeNull();
  rememberLastDocumentV1([tab, device], key, house);
  rememberLastDocumentV1([createMemoryStoragePort(), device], key, school);
  expect(recallLastDocumentV1([tab, device], key)).toEqual(house);
  expect(recallLastDocumentV1([createMemoryStoragePort(), device], key)).toEqual(school);
  tab.set(key, "{");
  expect(recallLastDocumentV1([tab, device], key)).toEqual(school);
  expect(lastDocumentStoresV1({ ownsPage: false, storage: device })).toEqual([device]);
  expect(lastDocumentStoresV1({ ownsPage: true, storage: device })).toHaveLength(2);
});

it("closes the shell's own autosave before a document is kept and reopens it when keeping fails", async () => {
  const calls: string[] = [];
  let open: string | undefined = "autosave";
  const released = new ReleasedDocumentsV1<string>(), archive = new Uint8Array([1]);
  const autosave = autosaveReleaseV1<string>({
    open: () => open,
    key: () => "house",
    hold: (session) => { calls.push(`hold ${session}`); },
    released,
    close: async (session) => { calls.push(`close ${session}`); open = undefined; },
    reopen: async (session) => { calls.push(`reopen ${session}`); open = session; },
  });
  await autosave.restore();
  await autosave.release(archive);
  await autosave.release(archive);
  await autosave.restore();
  await autosave.restore();
  expect(calls).toEqual(["hold autosave", "close autosave", "reopen autosave"]);
  await autosave.release(archive);
  autosave.commit();
  expect(released.claim(() => true)).toEqual([]);
  await autosave.restore();
  expect(calls.slice(3)).toEqual(["hold autosave", "close autosave"]);
});

it("names the open document in the page title, also where the app states no title of its own", () => {
  document.title = "page";
  const Title = (props: Readonly<{ owns: boolean; base: string; name: string | null }>) => (useDocumentTitleV1(props.owns, props.base, props.name), null);
  const view = render(<Title owns base="" name="House" />);
  expect(document.title).toBe(documentTitleV1("House", "page"));
  view.rerender(<Title owns base="" name={null} />);
  expect(document.title).toBe("page");
  view.rerender(<Title owns base="App" name="House" />);
  expect(document.title).toBe(documentTitleV1("House", "App"));
  view.rerender(<Title owns={false} base="Other" name="School" />);
  expect(document.title).toBe(documentTitleV1("House", "App"));
});

it("keeps the document's name in the page title when the site changes language", async () => {
  const texts = (en: string, de: string) => ({ en, de });
  const navigation = { title: texts("Blocks", "Bausteine"), label: texts("Editors", "Editoren"), home: { href: "/", name: texts("Start", "Start") }, recovery: { title: texts("Stopped", "Angehalten"), message: texts("Reload", "Neu laden"), reload: texts("Reload", "Neu laden"), back: texts("Back", "Zurück") }, editors: [{ current: true, href: "/", name: texts("Block", "Baustein"), purpose: texts("Parts", "Teile") }] };
  const i18n = createShellI18nInstance("en");
  const Page = ({ name }: { readonly name: string | null }) => {
    useDocumentTitleV1(true, "Studio", name);
    return <UiI18nProvider instance={i18n}><ShellSiteNavigation navigation={navigation} /></UiI18nProvider>;
  };
  const view = render(<Page name="Halle" />);
  await React.act(async () => { await i18n.changeLanguage("de"); });
  expect([document.documentElement.lang, document.title]).toEqual(["de", "Halle — Studio"]);
  view.rerender(<Page name={null} />);
  await React.act(async () => { await i18n.changeLanguage("en"); });
  expect(document.title).toBe("Blocks");
});
