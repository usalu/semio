import { describe, expect, it, vi } from "vitest";
import { encodePackValue } from "@semio-tech/framework/packs";
import cases from "../🧫️fixtures/🔣️.json";
import { naturalFileActionV1, naturalFileToldV1, sendNaturalFilesToActionV1 } from "../../../🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts";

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

  it("reads nothing out of bytes that are no notice", () => {
    expect(naturalFileToldV1(new Uint8Array([255, 0, 7]))).toBeNull();
    expect(naturalFileToldV1(encodePackValue({ message: "x" }))).toBeNull();
    expect(naturalFileToldV1(undefined)).toBeNull();
  });
});
