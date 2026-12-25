import { describe, expect, it, vi } from "vitest";
import { encodePackValue } from "@semio-tech/framework/packs";
import { pickedFileOtherEntryTextV1 } from "../../../🏛️ShellHost/📂️picked-file-opening/🟦️.ts";
import { syncShellLabelLocale } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { typedOperationFaultError } from "../../📬️typed-result/🟦️.ts";
import { settledFaultNoticeV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import cases from "../🧫️fixtures/🔣️.json";
import { naturalFileActionV1, naturalFileEntryV1, naturalFileToldV1, sendNaturalFilesToActionV1 } from "../../../🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts";

describe("file-taking actions", () => {
  it.each(cases.actions)("reads the declaration: $name", ({ defaults, expected }) => {
    const app = { windowKinds: [], actions: [{ id: "importDrawing", args: Object.entries(defaults).map(([id, value]) => ({ id, default: value })) }] };
    expect(naturalFileActionV1(app as never, "importDrawing")).toEqual(expected);
  });

  it("sends accepted files with the picked extension and refuses the rest", async () => {
    const send = vi.fn(async () => {});
    const notices: string[] = [];
    await sendNaturalFilesToActionV1({
      spec: { accept: [".dxf", ".pdf"], mediaType: "application/octet-stream", maximumBytes: 10 }, actionId: "importDrawing", args: new Uint8Array([1]), instanceId: 4, send, word: (told) => ({ text: told.code, kind: "error", code: told.code }), show: () => {},
      files: [new File(["abc"], "A.DXF"), new File(["x".repeat(11)], "big.pdf"), new File(["a"], "a.png")],
      track: () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => {} }),
      notify: (notice, name, options) => notices.push(`${notice} ${name} ${options?.maximumBytes}`), current: () => true,
    });
    expect(send).toHaveBeenCalledTimes(1);
    expect(send).toHaveBeenCalledWith(4, { formatKind: "importDrawing", extension: ".dxf", mediaType: "application/octet-stream", binary: true }, { id: "importDrawing", args: new Uint8Array([1]) }, expect.anything(), expect.anything());
    expect(notices).toEqual(["import-size-limit big.pdf 10", "action-file-failed a.png undefined"]);
  });

  it("sends several files as one operation, bytes joined and listed in order, and names each it leaves out", async () => {
    const send = vi.fn(async () => {});
    const notices: string[] = [];
    await sendNaturalFilesToActionV1({
      spec: { accept: [".png", ".svg"], mediaType: "application/octet-stream", maximumBytes: 10, maximumCount: 4 }, actionId: "importImage", args: new Uint8Array(), batchArgs: (files) => encodePackValue({ files }), instanceId: 4, send, word: (told) => ({ text: told.code, kind: "info", code: told.code }), show: () => {},
      files: [new File(["abcd"], "a.png", { type: "image/png" }), new File(["x"], "notes.txt"), new File(["123456789"], "big.png"), new File(["efg"], "b.bin", { type: "image/svg+xml" })],
      track: () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => {} }),
      notify: (notice, name) => notices.push(`${notice} ${name}`), current: () => true,
    });
    expect(send).toHaveBeenCalledTimes(1);
    const [, declaration, action, file] = send.mock.calls[0] as unknown as [number, { extension: string }, { args: Uint8Array }, Blob];
    expect([declaration.extension, file.size]).toEqual([".png", 7]);
    expect(action.args).toEqual(encodePackValue({ files: [{ name: "a.png", mediaType: "image/png", byteLength: 4 }, { name: "b.bin", mediaType: "image/svg+xml", byteLength: 3 }] }));
    expect(notices).toEqual(["action-file-failed notes.txt", "import-size-limit big.png"]);
  });

  it("tells a success notice and a refusal through the shell's notice words", async () => {
    const packed = (code: string) => encodePackValue({ code, severity: "warning", params: { name: "a" } }) as Uint8Array;
    const shown: string[] = [];
    const notices: string[] = [];
    let call = 0;
    await sendNaturalFilesToActionV1({
      spec: { accept: [".bcf"], mediaType: "application/octet-stream", maximumBytes: 10 }, actionId: "importIssues", args: new Uint8Array(), instanceId: 4,
      send: async (_instance, _declaration, _action, _file, control) => {
        if (++call === 1) control.notice?.(packed("bcf.skipped"));
        else throw Object.assign(new Error("natural-source.refused"), { fault: packed("bcf.no-topics") });
      },
      files: [new File(["a"], "a.bcf"), new File(["b"], "b.bcf")],
      track: () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => {} }),
      notify: (notice, name, options) => notices.push(`${notice} ${name} ${options?.detail}`),
      word: (told) => ({ text: `${told.code} ${told.params?.name}`, kind: "warning", code: told.code }), show: (words) => shown.push(words.text), current: () => true,
    });
    expect(shown).toEqual(["bcf.skipped a"]);
    expect(notices).toEqual(["action-file-failed b.bcf bcf.no-topics a"]);
  });

  it.each(cases.mediaRefusals)("tells a media port refusal in the app's words: $name", async ({ display, locale, detail }) => {
    syncShellLabelLocale(locale as "en" | "de");
    const app = { faultNotices: cases.faultNotices };
    const details: (string | undefined)[] = [];
    await sendNaturalFilesToActionV1({
      spec: { accept: [".bcf"], mediaType: "application/octet-stream", maximumBytes: 10 }, actionId: "importIssues", args: new Uint8Array(), instanceId: 4,
      send: async () => { throw typedOperationFaultError(display); },
      files: [new File(["a"], "a.bcf")],
      track: () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => {} }),
      notify: (_notice, _name, options) => details.push(options?.detail),
      word: (told) => settledFaultNoticeV1(told, app as never, "native"), show: () => {}, current: () => true,
    });
    expect(details).toEqual([detail ?? undefined]);
  });

  it.each([["en", "“a.bcf” cannot be opened as a document. To take it into this document, choose “Import Issues”."], ["de", "„a.bcf“ kann nicht als Dokument geöffnet werden. Um die Datei in dieses Dokument zu übernehmen, wähle „Import Issues“."]])("names the entry that takes a file Open file cannot open, in %s", (locale, text) => {
    const app = { windowKinds: [], commands: [{ id: "importIssues", label: "Import Issues", args: [{ id: "fileAccept", default: ".bcf" }, { id: "fileMediaType", default: "application/zip" }, { id: "fileMaximumBytes", default: 9 }] }] };
    const entry = naturalFileEntryV1(app as never, "a.BCF");
    expect(entry?.id).toBe("importIssues");
    expect(pickedFileOtherEntryTextV1(entry?.label as unknown as string, "a.bcf", locale)).toBe(text);
    expect(naturalFileEntryV1(app as never, "a.dxf")).toBeNull();
  });

  it("reads nothing out of bytes that are no notice", () => {
    expect(naturalFileToldV1(new Uint8Array([255, 0, 7]))).toBeNull();
    expect(naturalFileToldV1(encodePackValue({ message: "x" }))).toBeNull();
    expect(naturalFileToldV1(undefined)).toBeNull();
  });
});
