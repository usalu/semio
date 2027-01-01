/** 📏️ A document that is getting full or has become too large to save, against the archive codec, the command pages and the worker's status events. */
import { describe, expect, it, vi } from "vitest";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import memberCases from "../../../../📡️spr/🧵️channel/📦️archive/🧪️tests/🧫️fixtures/📏️member-bytes.json" with { type: "json" };
import { GUEST_HOST_ANSWER_CEILING_BYTES } from "@semio-tech/framework-trace/memory";
import { createShardCommandIngressPages } from "@semio-tech/framework/actor/shard-client/wire";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES, decodeDocumentArchiveBytes, documentArchiveEncodedLength } from "@semio-tech/framework/wire-contracts";
import { FolderArchivePersistenceV1 } from "../../🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { handleDocumentEventMessage } from "../../🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts";
import { OpenWithPromptHostV1 } from "../../🧱️elements/🏛️ShellHost/🧭️open-with/🟦️.tsx";
import { deriveSavedStateV1, saveFailureTextV1 } from "../../🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { archiveExcessV1, DOCUMENT_FILLING_LABEL_V1, DocumentFillWatchV1, documentTooLargeTextV1, encodedArchiveExcessV1, holdViewOnlyV1, isViewOnlyV1, documentFillingTextV1, encodeSavableArchiveV1, SAVED_DOCUMENT_MAXIMUM_BYTES_V1, tellDocumentFillingV1 } from "../../🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts";

const archive = (bytes: number) => ({ parent_pack: new Uint8Array(1), parent_spr: new Uint8Array(bytes), members: [] });
type Document = Parameters<typeof archiveExcessV1>[0];

function largestArchive(make: (payload: Uint8Array) => Document): Document {
  const capacity = new Uint8Array(SAVED_DOCUMENT_MAXIMUM_BYTES_V1);
  let lower = 0, upper = capacity.length;
  while (lower + 1 < upper) {
    const next = Math.floor((lower + upper) / 2);
    if (documentArchiveEncodedLength(make(capacity.subarray(0, next))) <= capacity.length) lower = next;
    else upper = next;
  }
  return make(capacity.subarray(0, lower));
}

describe("the size of a saved document", () => {
  it("saves up to the largest archive that opens again and nothing above it", () => {
    const document = largestArchive(parent_spr => ({ parent_pack: new Uint8Array(1), parent_spr, members: [] }));
    const bytes = encodeSavableArchiveV1(document)!;
    expect(bytes.length).toBe(SAVED_DOCUMENT_MAXIMUM_BYTES_V1);
    expect(decodeDocumentArchiveBytes(bytes).parent_spr.length).toBe(document.parent_spr.length);
    const pages = (length: number, kind = 32) => [...createShardCommandIngressPages({ owner: 0n, generation: 0n, commandIndex: 0, commandCount: 1, instance: 0, seq: 1, command: new Uint8Array(length).fill(kind, 0, 1) } as unknown as Parameters<typeof createShardCommandIngressPages>[0])].length;
    expect(pages(bytes.length + 32)).toBeGreaterThan(0);
    expect(SAVED_DOCUMENT_MAXIMUM_BYTES_V1).toBeGreaterThan(GUEST_HOST_ANSWER_CEILING_BYTES);
    expect(() => pages(GUEST_HOST_ANSWER_CEILING_BYTES + 1, 0)).toThrow();
    expect(encodeSavableArchiveV1(archive(DOCUMENT_ARCHIVE_MAXIMUM_BYTES + 1))).toBeNull();
  });

  it("applies the member bound just below and just above it, before and after encoding", () => {
    const holding = (bytes: number) => ({ parent_pack: new Uint8Array(1), parent_spr: new Uint8Array(1), members: [{ ordinal: 0, reference: { artifact_id: "a", artifact_kind: "b", standard: "c", subset: "d" }, owner: { parent: { artifact_id: "e", artifact_kind: "f", standard: "g", subset: "h" }, slot: "i", child_id: "a" }, envelope_pack: new Uint8Array(bytes) }] }) as unknown as Parameters<typeof archiveExcessV1>[0];
    const oracle = new Ajv({ strict: true }).compile({ type: "integer", maximum: DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES });
    for (const { bytes, allowed } of memberCases.cases) {
      expect(oracle(bytes)).toBe(allowed);
      expect(archiveExcessV1(holding(bytes)) === null).toBe(allowed);
    }
    const excess = archiveExcessV1(holding(DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES + 1))!;
    expect(excess).toEqual({ part: "member", bytes: DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES + 1, maximumBytes: DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES });
    expect(encodeSavableArchiveV1(holding(DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES + 1))).toBeNull();
    expect(documentTooLargeTextV1("import", excess, "a.zip", "en")).toBe("“a.zip” was not opened. A part of it takes 4.01 MiB; a part can be at most 4 MiB.");
  });

  it("applies the document bound to encoded bytes and words the size and the limit", () => {
    expect(encodedArchiveExcessV1(new Uint8Array(SAVED_DOCUMENT_MAXIMUM_BYTES_V1))).toBeNull();
    const excess = encodedArchiveExcessV1(new Uint8Array(SAVED_DOCUMENT_MAXIMUM_BYTES_V1 + 1))!;
    expect(excess.part).toBe("document");
    expect(documentTooLargeTextV1("kept", excess, "Haus", "de")).toBe("„Haus“ wurde nicht gespeichert; früher Gespeichertes bleibt unverändert. Es belegt 128,01 MiB; ein Dokument darf höchstens 128 MiB groß sein.");
  });

  it("gives back the same document at each limit, and no reader allows less than is saved", () => {
    const member = { ordinal: 0, reference: { artifact_id: "a", artifact_kind: "b", standard: "c", subset: "d" }, owner: { parent: { artifact_id: "e", artifact_kind: "f", standard: "g", subset: "h" }, slot: "i", child_id: "a" }, envelope_pack: new Uint8Array(DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES) };
    const atLimit = [
      () => largestArchive(parent_spr => ({ parent_pack: new Uint8Array(1), parent_spr, members: [] })),
      () => largestArchive(parent_pack => ({ parent_pack, parent_spr: new Uint8Array(1), members: [] })),
      () => ({ parent_pack: new Uint8Array(1), parent_spr: new Uint8Array(1), members: [member] } as unknown as Document),
    ];
    for (const atBoundary of atLimit) {
      const document = atBoundary();
      const saved = encodeSavableArchiveV1(document)!;
      expect(encodedArchiveExcessV1(saved)).toBeNull();
      const reopened = decodeDocumentArchiveBytes(saved);
      expect(archiveExcessV1(reopened)).toBeNull();
      expect(Buffer.from(encodeSavableArchiveV1(reopened)!).equals(Buffer.from(saved))).toBe(true);
    }
    const source = (path: string): string => readFileSync(new URL(path, import.meta.url), "utf8");
    const folder = "../../../../🔌️plugin/⚛️reactor/🚪️lifetime/📥️folder-load.rs";
    const wgpu = "../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging";
    for (const limit of ["archive_bytes", "pack_bytes", "spr_bytes"]) expect(source(folder)).toContain(`${limit}: ARCHIVE_BYTES,`);
    expect(source(folder)).toContain("const ARCHIVE_BYTES: usize = semio_os_kernel::channel::DOCUMENT_ARCHIVE_MAXIMUM_BYTES;");
    expect(source(`${wgpu}/🪝️window-actions/📎️local-folders/📥️restore.rs`)).toContain("const NATIVE_FOLDER_ARCHIVE_REOPEN_MAXIMUM_BYTES: usize = protocol::channel::DOCUMENT_ARCHIVE_MAXIMUM_BYTES;");
    expect(DOCUMENT_ARCHIVE_MAXIMUM_BYTES).toBeGreaterThanOrEqual(SAVED_DOCUMENT_MAXIMUM_BYTES_V1);
    expect(source(`${wgpu}/📂️doc-open/🎨️theme-file-import-and-accessibility/🗂️kept-open.rs`)).toContain("let limit = protocol::channel::archive_schema::DOCUMENT_ARCHIVE_MAXIMUM_BYTES;");
    expect(source("../../../../🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs")).toContain("document_archive_member_extent_allowed(bytes)");
  });

  it("keeps the saved bytes when any later write, an undo included, passes the limit, and counts exactly what the reader opens", () => {
    const maximum = 4_096;
    const written = (pack: number, history: number) => ({ parent_pack: new Uint8Array(pack), parent_spr: new Uint8Array(history), members: [] });
    const writes = [written(1_024, 1_024), written(1_024, 1_536), written(2_048, 1_900), written(512, 3_000), written(2_048, 3_100), written(2_048, 3_200)];
    let saved: Uint8Array | null = null;
    const kept = writes.map((document) => {
      const bytes = encodeSavableArchiveV1(document, maximum);
      if (bytes !== null) saved = bytes;
      return bytes !== null;
    });
    expect(kept).toEqual([true, true, true, true, false, false]);
    expect(saved!.length).toBeLessThanOrEqual(maximum);
    const reopened = decodeDocumentArchiveBytes(saved!);
    expect([reopened.parent_pack.length, reopened.parent_spr.length]).toEqual([512, 3_000]);
    for (const document of writes) expect(archiveExcessV1(document, maximum) === null).toBe(document.parent_pack.length + document.parent_spr.length <= maximum);
  });

  it("asks to view read-only as a question without options", async () => {
    const host = new OpenWithPromptHostV1();
    const signal = new AbortController().signal;
    const viewed = host.request({ name: "a.ifc", options: [], signal, text: { title: "t" } });
    host.choose(host.snapshot()!.id, "");
    expect(await viewed).toBe("");
    const dismissed = host.request({ name: "a.ifc", options: [], signal });
    host.cancel(host.snapshot()!.id);
    expect(await dismissed).toBeNull();
  });

  it("marks only the instance that is viewed read-only", () => {
    const program = {};
    holdViewOnlyV1(program, 3);
    expect([isViewOnlyV1(program, 3), isViewOnlyV1(program, 4), isViewOnlyV1({}, 3)]).toEqual([true, false, false]);
  });

  it("tells once per step of five percent from 75 on", () => {
    const watch = new DocumentFillWatchV1();
    const told = [10, 74, 75, 76, 79, 80, 78, 91, 94, 95, 100, 100].map((percent) => watch.due(percent * 1000, 100_000));
    expect(told).toEqual([null, null, 75, null, null, 80, null, 91, null, 95, 100, null]);
    expect(documentFillingTextV1(80, "en")).toBe(DOCUMENT_FILLING_LABEL_V1.en.replace("{percent}", "80"));
    expect(documentFillingTextV1(80, "de")).toBe(DOCUMENT_FILLING_LABEL_V1.de.replace("{percent}", "80"));
    expect(documentFillingTextV1(80, "fr")).toContain(" | ");
  });

  it("leaves the notice of the import on screen and warns afterwards, unless the document closed", () => {
    vi.useFakeTimers();
    try {
      const show = vi.fn();
      for (const open of [true, false]) tellDocumentFillingV1(80, () => open, { current: "de" }, { current: show });
      vi.advanceTimersByTime(3_999);
      expect(show).not.toHaveBeenCalled();
      vi.advanceTimersByTime(1);
      expect(show).toHaveBeenCalledTimes(1);
      expect(show).toHaveBeenCalledWith(documentFillingTextV1(80, "de"), "warning", "shell.document-filling");
    } finally {
      vi.useRealTimers();
    }
  });

  it("stays unsaved and worded while the store keeps reporting", () => {
    const publishDocumentStatus = vi.fn(() => true);
    const host = globalThis as { window?: unknown };
    const before = host.window;
    host.window = { semioWgpuHubProjection: { publishDocumentStatus } };
    try {
      const dispatch = vi.fn();
      const entry = { clientInstanceId: "live", tooLarge: true, persistence: new FolderArchivePersistenceV1(async () => {}) };
      const send = (status: object) => handleDocumentEventMessage({ openDocumentSessionsRef: { current: new Map([["doc", entry]]) }, dispatch, message: { kind: "event", documentId: "doc", clientInstanceId: "live", event: { kind: "status", ...status } } } as unknown as Parameters<typeof handleDocumentEventMessage>[0]);
      const shown = () => deriveSavedStateV1(dispatch.mock.lastCall![0].status);
      for (const pendingMutations of [1, 0]) {
        send({ persisted: pendingMutations === 0, pendingMutations, remote: { kind: "detached" } });
        expect(shown()).toEqual({ kind: "unsaved", pending: pendingMutations, failure: { code: "document-too-large" } });
      }
      expect(saveFailureTextV1({ code: "document-too-large" }, "en")).toContain("too large to save");
      entry.tooLarge = false;
      send({ persisted: true, pendingMutations: 0, remote: { kind: "detached" } });
      expect(shown()).toEqual({ kind: "saved" });
      expect(publishDocumentStatus).toHaveBeenCalledTimes(3);
    } finally {
      host.window = before;
    }
  });
});
