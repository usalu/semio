/** 🖼️ Laws of the last picture: what is stored obeys its schema, only the exact saved bytes and this page version bring it back, and on screen it stays read only until the real windows stand. */
// @vitest-environment jsdom
import surfaceRows from "../../../../🧪️tests/🎞️editor-feedback/surface-rows.json";
import Ajv from "ajv";
import { createHash } from "node:crypto";
import { gunzipSync } from "node:zlib";
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import schema from "../../🧬️schema/🖼️last-picture/🔣️.json" with { type: "json" };
import cases from "../../🧫️fixtures/🖼️last-picture.json" with { type: "json" };
import {
  encodeLastPictureBodyV1,
  forgetLastPictureV1,
  isLastPictureBodyV1,
  isLastPictureHeaderV1,
  lastPictureDigestV1,
  lastPictureGeometryV1,
  lastPictureLanesV1,
  lastPicturePointerV1,
  lastPictureStorageShortV1,
  pointLastPictureV1,
  readLastPictureV1,
  writeLastPictureV1,
  type LastPictureBodyV1,
  type LastPictureRecordV1,
  type LastPictureRecordsV1,
} from "../../🖼️last-picture/🟦️.ts";
import { lastPictureFateV1, lastPictureKeyPassesV1, lastPicturePercentV1, lastPictureShownV1, LastPictureViewV1 } from "../../🖼️last-picture/🟦️.tsx";
import { world3dShownV1 } from "../../🖼️last-picture/🪞️shown/🟦️.ts";
import { recordWorldDraw, watchWorldGlbDrawV1 } from "../../🧱️instance-layers/🧾️draw-receipts/🟦️.ts";
import draw from "../🧾️glb-draw/demand-draw.json" with { type: "json" };
import { createDocumentOpeningV1 } from "../../../🏛️ShellHost/🛟️browser-recovery/🟦️.ts";
import { browserFolderV1, type BrowserDocumentRecordsV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";

vi.mock("../../🟦️.tsx", () => ({ World3dHost: ({ node }: { node: { surfaceId: string } }) => <div data-testid={node.surfaceId} tabIndex={0} /> }));

const key = cases.header.key;
const body = (): LastPictureBodyV1 => structuredClone({ area: cases.area, windows: [cases.window], content: { "c7a92936a256490c.64": cases.mesh } }) as unknown as LastPictureBodyV1;
const saved = new TextEncoder().encode("the saved archive");

function memory(): LastPictureRecordsV1 & { readonly held: Map<string, LastPictureRecordV1> } {
  const held = new Map<string, LastPictureRecordV1>();
  return {
    held,
    read: async (at) => held.get(at),
    list: async () => [...held.values()],
    write: async (record, drop) => {
      for (const gone of drop) held.delete(gone);
      held.set(record.key, record);
    },
    remove: async (at) => void held.delete(at),
    clear: async () => held.clear(),
  };
}

const keep = async (records: LastPictureRecordsV1, at = key, takenAtMs = 1) => writeLastPictureV1(records, { key: at, documentId: "d1", digest: await lastPictureDigestV1(saved), takenAtMs, body: body(), page: "page-1" });

const changed = (value: unknown, path: readonly (string | number)[], next: unknown): unknown => {
  if (path.length === 0) return value;
  const copy = structuredClone(value) as Record<string | number, unknown>;
  copy[path[0]!] = path.length === 1 ? next : changed(copy[path[0]!], path.slice(1), next);
  return copy;
};

describe("last picture record", () => {
  const validate = new Ajv({ allErrors: true }).compile(schema);

  it("judges every header as the schema does", () => {
    for (const one of cases.headerCases) {
      const header = { ...cases.header, ...one.change };
      expect(validate({ ...header, body: body() }), one.id).toBe(one.valid);
      expect(isLastPictureHeaderV1({ ...header, body: new Uint8Array(1) }), one.id).toBe(one.valid);
    }
  });

  it("judges every body as the schema does", () => {
    for (const one of cases.bodyCases) {
      const candidate = changed(body(), one.path, one.value);
      expect(validate({ ...cases.header, body: candidate }), one.id).toBe(one.valid);
      expect(isLastPictureBodyV1(candidate), one.id).toBe(one.valid);
    }
  });

  it("names the saved bytes as node does and packs the body as gzip any reader opens", async () => {
    expect(await lastPictureDigestV1(saved)).toBe(createHash("sha256").update(saved).digest("hex"));
    expect(JSON.parse(gunzipSync(await encodeLastPictureBodyV1(body())).toString("utf8"))).toEqual(body());
  });

  it("comes back only for the same bytes, page version and document", async () => {
    const records = memory();
    await keep(records);
    expect((await readLastPictureV1(records, { key, documentId: "d1" }, async () => saved, "page-1"))?.body).toEqual(body());
    expect(await readLastPictureV1(records, { key, documentId: "d1" }, async () => new TextEncoder().encode("another tab saved"), "page-1")).toBeNull();
    expect(await readLastPictureV1(records, { key, documentId: "d1" }, async () => saved, "page-2")).toBeNull();
    expect(await readLastPictureV1(records, { key: "other", documentId: "d1" }, async () => saved, "page-1")).toBeNull();
    const record = records.held.get(key)!;
    records.held.set(key, { ...record, body: record.body.slice(0, record.body.length - 4), bytes: record.body.length - 4 });
    expect(await readLastPictureV1(records, { key, documentId: "d1" }, async () => saved, "page-1")).toBeNull();
    await writeLastPictureV1(records, { key, documentId: "d1", digest: await lastPictureDigestV1(saved), takenAtMs: 1, body: { ...body(), content: {} }, page: "page-1" });
    expect(await readLastPictureV1(records, { key, documentId: "d1" }, async () => saved, "page-1")).toBeNull();
  });

  it("keeps the newest three documents", async () => {
    const records = memory();
    for (const [index, at] of ["a", "b", "c", "d", "e"].entries()) await keep(records, at, index);
    expect([...records.held.keys()].sort()).toEqual(["c", "d", "e"]);
  });

  it("is not kept when the browser's storage runs short", () => {
    expect(lastPictureStorageShortV1({ usage: 100, quota: 10_000_000_000 })).toBe(false);
    expect(lastPictureStorageShortV1({ usage: 9_500_000_000, quota: 10_000_000_000 })).toBe(true);
    expect(lastPictureStorageShortV1({ usage: 0, quota: 32 * 1024 * 1024 })).toBe(true);
    expect(lastPictureStorageShortV1(undefined)).toBe(false);
  });

  it("is dropped before a document fails to be saved", async () => {
    let full = true;
    const order: string[] = [];
    const records = {
      head: async () => undefined,
      commit: async () => {
        order.push("commit");
        if (full) throw new DOMException("full", "QuotaExceededError");
      },
    } as unknown as BrowserDocumentRecordsV1;
    const folder = browserFolderV1({ records, locks: undefined, channel: { post: () => {}, listen: () => () => {} }, now: () => 0, reclaim: async () => void (order.push("reclaim"), (full = false)) });
    const answer = await folder.request("/x?uri=folder:///@browser/a&documentId=d1", { method: "PUT", body: new ArrayBuffer(1) }, "tab");
    expect([answer.status, order]).toEqual([200, ["commit", "reclaim", "commit"]]);
  });

  it("takes the drawing lanes with nothing picked, and nothing while a mesh is missing", () => {
    const scene = { cameraJson: "{}", meshesJson: cases.window.lanes.meshesJson, instancesJson: '[{"id":"a","selected":true,"hovered":true}]', selectionJson: '{"selectedIds":["a"],"gumballActive":true,"showEdges":false}', vorticesJson: "[1]", meshContent: new Map([["c7a92936a256490c.64", cases.mesh]]) };
    const taken = lastPictureLanesV1(scene)!;
    expect(JSON.parse(taken.lanes.instancesJson)).toEqual([{ id: "a", selected: false, hovered: false }]);
    expect(JSON.parse(taken.lanes.selectionJson!)).toMatchObject({ selectedIds: [], interactive: false, showEdges: false });
    expect(Object.keys(taken.lanes).sort()).toEqual(["instancesJson", "meshesJson", "selectionJson", "vorticesJson"]);
    expect([...taken.content.keys()]).toEqual(["c7a92936a256490c.64"]);
    expect(lastPictureLanesV1({ ...scene, meshContent: new Map() })).toBeNull();
  });

  it("places windows as fractions of the canvas", () => {
    expect(lastPictureGeometryV1(cases.geometry.shell, cases.geometry.area, cases.geometry.windows)).toEqual(cases.geometry.expected);
  });

  it("forgets the pointer of a document the person left", () => {
    pointLastPictureV1({ key, documentId: "d1" });
    forgetLastPictureV1("d2");
    expect(lastPicturePointerV1()).toEqual({ key, documentId: "d1" });
    forgetLastPictureV1("d1");
    expect(lastPicturePointerV1()).toBeNull();
  });

  it("follows the opening, the keys and the real counter", () => {
    for (const one of cases.fates) expect(lastPictureFateV1(one.state as never, "d1", one.begun, 1_000), one.id).toBe(one.fate);
    for (const one of cases.keys) expect(lastPictureKeyPassesV1({ key: one.key, isComposing: one.composing === true, defaultPrevented: one.handled === true, metaKey: one.meta === true, ctrlKey: false, altKey: false }, { control: one.target === "control", field: one.target === "field", window: one.target === "window" }), `${one.key} ${one.target}`).toBe(one.passes);
    for (const one of cases.percent) expect(lastPicturePercentV1({ kind: "loading", documentId: "d1", phase: one.phase, completed: one.completed, total: one.total } as never)).toBe(one.percent);
  });
});

describe("last picture on screen", () => {
  beforeEach(() => {
    localStorage.clear();
    sessionStorage.clear();
    pointLastPictureV1({ key, documentId: "d1" });
  });
  afterEach(() => cleanup());

  const show = async (locale: string, bytes = saved) => {
    const records = memory();
    await keep(records);
    const opening = createDocumentOpeningV1(() => Date.now());
    const view = render(<LastPictureViewV1 folder={{ read: async () => bytes } as never} locale={locale} records={records} opening={opening} page="page-1" />);
    await act(() => new Promise((done) => setTimeout(done, 50)));
    return { view, opening, picture: () => view.container.querySelector("[data-semio-last-picture]") };
  };

  it("checks the picture's document before reading the saved archive", async () => {
    const records = memory();
    await keep(records);
    pointLastPictureV1({ key, documentId: "d2" });
    const read = vi.fn(async () => saved);
    const opening = createDocumentOpeningV1(() => Date.now());
    const view = render(<LastPictureViewV1 folder={{ read } as never} locale="en" records={records} opening={opening} page="page-1" />);
    await act(async () => {});
    expect(read).not.toHaveBeenCalled();
    expect(view.container.querySelector("[data-semio-last-picture]")).toBeNull();
  });

  it("draws each window read only, says the real progress in English and German and answers a click", async () => {
    for (const [locale, opening_, notice] of [["en", "Opening…", "still opening"], ["de", "Wird geöffnet…", "noch geöffnet"]] as const) {
      const { view, opening, picture } = await show(locale);
      expect(view.queryByTestId("window:cad-play-shape")).not.toBeNull();
      const progress = view.getByRole("progressbar");
      const strip = progress.closest("[data-opening-progress]");
      expect(strip?.classList.contains(surfaceRows.opening.anchor)).toBe(true);
      expect(progress.closest("[data-shared-border-scroll]")?.getAttribute("data-shared-border-scroll")).toBe(surfaceRows.opening.axis);
      const viewport = progress.closest<HTMLElement>("[data-shared-border-scroll]")!;
      for (const key of surfaceRows.opening.scrollKeys) fireEvent.keyDown(viewport, { key });
      expect(picture()!.querySelector("[data-semio-last-picture-notice]")!.textContent).toBe("");
      expect(lastPictureShownV1.get()).toBe(true);
      act(() => opening.counted("d1", 120, 515));
      expect(picture()!.textContent).toContain(`${opening_} 23 %`);
      act(() => opening.counted("d1", 263_095, 263_115));
      expect(picture()!.textContent).not.toContain("%");
      expect(picture()!.textContent).toContain(locale === "en" ? "Rebuilding the model" : "Das Modell wird neu aufgebaut");
      act(() => opening.counted("d1", 120, 515));
      expect(picture()!.querySelector("progress")!.getAttribute("value")).toBe("23");
      const window_ = picture()!.querySelector("[data-semio-last-picture-window]")!;
      for (const type of ["pointerdown", "pointerup"]) fireEvent(window_, new MouseEvent(type, { bubbles: true, clientX: 5, clientY: 5 }));
      expect(picture()!.querySelector("[data-semio-last-picture-notice]")!.textContent).toContain(notice);
      cleanup();
    }
  });

  it("stays until every real window has drawn its frames", async () => {
    const { opening, picture } = await show("en");
    act(() => opening.loading("d1"));
    let drawn = false;
    const hide = world3dShownV1.show(() => ({ windowId: cases.window.id, documentId: "d1", drawn, scene: { instancesJson: cases.window.lanes.instancesJson } }) as never);
    act(() => opening.opened("d1"));
    await act(() => new Promise((done) => setTimeout(done, 100)));
    expect(picture()).not.toBeNull();
    drawn = true;
    act(() => world3dShownV1.touch());
    await act(() => new Promise((done) => setTimeout(done, 100)));
    expect(picture()).toBeNull();
    hide();
  });

  it("keeps a single-model opening picture until its exact GLB publishes in the current viewport", async () => {
    const { opening, picture } = await show("en");
    const viewport = document.createElement("section");
    const foreign = document.createElement("section");
    const current = document.createElement("canvas");
    const other = document.createElement("canvas");
    for (const [surface, canvas] of [[viewport, current], [foreign, other]] as const) {
      surface.dataset.meshesJson = "[]";
      surface.dataset.worldGeometryRevision = draw.verifiedRevision;
      surface.append(canvas);
      document.body.append(surface);
    }
    let ready = false;
    const hide = world3dShownV1.show(() => ({
      windowId: cases.window.id,
      documentId: "d1",
      drawn: ready,
      scene: { instancesJson: cases.window.lanes.instancesJson },
    }) as never);
    const stop = watchWorldGlbDrawV1(current, { surface: viewport, revision: draw.verifiedRevision, instance: draw.instance, mesh: draw.mesh, source: draw.source, committedRevision: draw.committedRevision }, () => {
      ready = true;
      world3dShownV1.touch();
    });
    try {
      act(() => opening.loading("d1"));
      act(() => opening.opened("d1"));
      await act(async () => {
        recordWorldDraw(current, viewport, draw.verifiedRevision, true, "inline", "inline", "inline", 3);
        recordWorldDraw(other, foreign, draw.verifiedRevision, true, draw.instance, draw.instance, draw.mesh, 3, draw.source, draw.committedRevision);
        recordWorldDraw(current, viewport, draw.verifiedRevision, true, draw.instance, draw.instance, draw.mesh, 3, "other.glb", draw.committedRevision);
      });
      expect(picture()).not.toBeNull();

      await act(async () => {
        recordWorldDraw(current, viewport, draw.verifiedRevision, true, draw.instance, draw.instance, draw.mesh, 3, draw.source, draw.committedRevision, true);
      });
      await act(() => new Promise(done => setTimeout(done, 100)));
      expect(picture()).toBeNull();
    } finally { stop(); hide(); viewport.remove(); foreign.remove(); }
  });

  it("shows nothing for other bytes, and goes when the opening fails or the document turns out to differ", async () => {
    expect((await show("en", new TextEncoder().encode("changed"))).picture()).toBeNull();
    cleanup();
    const failed = await show("en");
    act(() => failed.opening.failed("d1", saved));
    await act(() => new Promise((done) => setTimeout(done, 20)));
    expect(failed.picture()).toBeNull();
    expect(lastPictureShownV1.get()).toBe(false);
    cleanup();
    const differs = await show("en");
    act(() => differs.opening.loading("d1", { original: new TextEncoder().encode("another tab saved") }));
    await act(() => new Promise((done) => setTimeout(done, 20)));
    expect(differs.picture()).toBeNull();
  });
});
