// @vitest-environment node
import { describe, expect, it } from "vitest";
import { createWgpuPageHostIo } from "../../🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts";
import { DOCUMENT_TRANSFER_NOTICE_LABELS_V1, documentTransferNoticeTextV1 } from "../../🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { readSelectedFilesBoundedV1 } from "../../🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import dropWire from "../🧫️fixtures/🛬️host-file-drop/🔣️.json";
import sizeLimit from "../🧫️fixtures/📏️import-size-limit/🔣️.json";
import { createWgpuPickedFiles, holdDroppedFilesV1, WGPU_PICKED_FILE_CAPACITY, WGPU_PICKED_FILE_RANGE_MAX_BYTES } from "../../🎯️targets/🧊️wgpu/🛬️picked-files/🟦️.ts";

const file = (name: string, text: string, type = ""): File => new File([text], name, { type });

describe("the page's table of picked OS files", () => {
  it("holds a dropped file under a fresh token and reads exact byte ranges", async () => {
    const files = createWgpuPickedFiles();
    const row = files.hold(file("deck.pdf", "0123456789", "application/pdf"));
    expect(row).toEqual({ token: 1, name: "deck.pdf", size: 10, mime: "application/pdf" });
    expect(Array.from(await files.read(row.token, 2, 6))).toEqual(Array.from(new TextEncoder().encode("2345")));
    expect(files.hold(file("b.pdf", "x")).token).toBe(2);
  });

  it("refuses unknown, released and oversized reads", async () => {
    const files = createWgpuPickedFiles();
    const { token } = files.hold(file("a.pdf", "abc"));
    await expect(files.read(99, 0, 1)).rejects.toThrow("unknown-token");
    await expect(files.read(token, 2, 1)).rejects.toThrow("range");
    await expect(files.read(token, 0, WGPU_PICKED_FILE_RANGE_MAX_BYTES + 1)).rejects.toThrow("range");
    files.release(token);
    await expect(files.read(token, 0, 1)).rejects.toThrow("unknown-token");
  });

  it("releases the oldest file past its capacity", async () => {
    const files = createWgpuPickedFiles();
    const first = files.hold(file("first.pdf", "a"));
    for (let index = 0; index < WGPU_PICKED_FILE_CAPACITY; index += 1) files.hold(file(`f${index}.pdf`, "a"));
    await expect(files.read(first.token, 0, 1)).rejects.toThrow("unknown-token");
  });

  it("answers the host-io read door in base64 and the release door with an empty answer", async () => {
    const files = createWgpuPickedFiles();
    const { token } = files.hold(file("a.pdf", "hello"));
    const io = createWgpuPageHostIo(files);
    expect(await io(JSON.stringify({ op: "read-picked-file", token, start: 1, end: 4 }), null)).toBe(btoa("ell"));
    expect(await io(JSON.stringify({ op: "release-picked-file", token }), null)).toBe("");
    await expect(io(JSON.stringify({ op: "read-picked-file", token, start: 0, end: 1 }), null)).rejects.toThrow("unknown-token");
  });
});

describe("the drop the page hands to the Worker", () => {
  it("names each held file with its canvas drop point, exactly as the shell reads it", () => {
    const dropped = holdDroppedFilesV1(createWgpuPickedFiles(), dropWire.files.map((row) => file(row.name, "x".repeat(row.size), row.mime)), dropWire.client, dropWire.canvas);
    expect(JSON.parse(JSON.stringify(dropped))).toEqual(dropWire.wire);
  });
});

describe("a dropped file the shell imports", () => {
  const read = async (held: File, maxFileBytes: number) => {
    const files = createWgpuPickedFiles();
    const { token } = files.hold(held);
    const io = createWgpuPageHostIo(files);
    const request = JSON.stringify({ op: "import-held-file", token, readAs: "dataUrl", maxFileBytes });
    return { answer: JSON.parse(await io(request, null)), again: io(request, null) };
  };

  it("answers the bytes a picker would, once", async () => {
    const { answer, again } = await read(file("chair.glb", "glTF\u0002"), 16);
    expect(answer).toEqual([{ name: "chair.glb", contents: expect.stringMatching(/^data:[^,]*;base64,/) }]);
    expect(Buffer.from(answer[0].contents.split(",")[1], "base64").toString()).toBe("glTF\u0002");
    await expect(again).rejects.toThrow("unknown-token");
  });

  it("refuses a file above the limit like the picker", async () => {
    const { answer, again } = await read(file("large.glb", "0123456789"), 4);
    expect(answer).toEqual({ refusal: { notice: "import-size-limit", file: "large.glb", maximumBytes: 4 } });
    await expect(again).rejects.toThrow("unknown-token");
  });
});

describe("the split picker", () => {
  it("holds selection without reading bytes until the import request", async () => {
    const selected = file("a.step", "content");
    let reads = 0;
    const original = selected.slice.bind(selected);
    selected.slice = (...args) => { reads += 1; return original(...args); };
    const input: Record<string, unknown> = { remove() {}, click() { (input as { files: readonly File[] }).files = [selected]; (input.onchange as () => void)(); } };
    (globalThis as { document?: unknown }).document = { createElement: () => input };
    try {
      const io = createWgpuPageHostIo();
      const rows = JSON.parse(await io(JSON.stringify({ op: "select-held-files", accept: ".step", multiple: true }), null));
      expect(reads).toBe(0);
      expect(rows).toEqual([{ token: 1, name: "a.step", size: 7, mime: "" }]);
      expect(JSON.parse(await io(JSON.stringify({ op: "import-held-file", token: rows[0].token, readAs: "text", maxFileBytes: 64 }), null))).toEqual([{ name: "a.step", contents: "content" }]);
      expect(reads).toBe(1);
    } finally { delete (globalThis as { document?: unknown }).document; }
  });
});

describe("the Open file catalog the Worker routes by", () => {
  it("flattens claims, owners, revision sniffs and package claims into one document", async () => {
    const claim = { kindId: "s.doc@1", shortId: "doc", aliases: [], mimes: ["application/x-doc"], extensions: [".doc"] };
    const catalog = {
      descriptors: () => [claim],
      artifactRefOf: (kindId: string) => (kindId === "s.doc@1" ? "s.doc@1/*" : kindId === "s.doc@2" ? "s.doc@2/*" : undefined),
      revisionsOf: () => [{ kindId: "s.doc@2", window: 64, contains: ["v2"] }],
      packageOf: (kindId: string) => (kindId === "s.doc@2" ? { mainPartContentTypes: ["x"], dialects: [] } : undefined),
    };
    const io = createWgpuPageHostIo(createWgpuPickedFiles(), catalog);
    const { formats } = JSON.parse(await io(JSON.stringify({ op: "format-claims" }), null));
    expect(formats).toEqual([{ ...claim, artifactRef: "s.doc@1/*", package: null, revisions: [{ kindId: "s.doc@2", artifactRef: "s.doc@2/*", package: { mainPartContentTypes: ["x"], dialects: [] }, window: 64, contains: ["v2"] }] }]);
    expect(JSON.parse(await createWgpuPageHostIo()(JSON.stringify({ op: "format-claims" }), null))).toEqual({ formats: [] });
    expect(await io(JSON.stringify({ op: "sha256-hex", text: "abc" }), null)).toBe("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
  });
});

describe("the file-open door's bounded pick", () => {
  const pickWith = async (picked: readonly File[], maxFileBytes: number): Promise<string> => {
    const input: Record<string, unknown> = { remove() {}, click() { (input as { files: readonly File[] }).files = picked; (input.onchange as () => void)(); } };
    const stub = { createElement: () => input };
    (globalThis as { document?: unknown }).document = stub;
    try {
      return await createWgpuPageHostIo()(JSON.stringify({ op: "request-file-open", accept: ".step", readAs: "text", multiple: false, maxFileBytes }), null);
    } finally {
      delete (globalThis as { document?: unknown }).document;
    }
  };

  it("answers an oversized file as a named refusal, never as an empty pick", async () => {
    expect(JSON.parse(await pickWith([file("big.step", "x".repeat(11))], 10))).toEqual({ refusal: { notice: "import-size-limit", file: "big.step", maximumBytes: 10 } });
  });

  it("answers a file within the bound as the picked files", async () => {
    expect(JSON.parse(await pickWith([file("ok.step", "x".repeat(10))], 10))).toEqual([{ name: "ok.step", contents: "x".repeat(10) }]);
  });

  it("tells a refused file to the person in English and German, naming the file, on every shell", () => {
    const label = DOCUMENT_TRANSFER_NOTICE_LABELS_V1["import-size-limit"];
    expect(label.en).toContain("{file}");
    expect(label.de).toContain("{file}");
    expect(label.en).not.toBe(label.de);
    expect(label.en).toContain("{limit}");
    expect(label.de).toContain("{limit}");
  });

  it("names the refused limit exactly as the shared fixture does, agreeing with Intl about the figure", () => {
    for (const row of sizeLimit.cases) {
      expect(documentTransferNoticeTextV1("import-size-limit", sizeLimit.file, "en", row.maximumBytes)).toBe(row.en);
      expect(documentTransferNoticeTextV1("import-size-limit", sizeLimit.file, "de", row.maximumBytes)).toBe(row.de);
      const mebi = row.maximumBytes >= 1_048_576;
      const figure = (locale: string) => new Intl.NumberFormat(locale, { useGrouping: false, roundingMode: "floor", minimumFractionDigits: mebi ? 1 : 0, maximumFractionDigits: mebi ? 1 : 0 } as Intl.NumberFormatOptions).format(row.maximumBytes / (mebi ? 1_048_576 : 1024));
      expect(row.en).toContain(`${figure("en")} ${mebi ? "MiB" : "KiB"}`);
      expect(row.de).toContain(`${figure("de")} ${mebi ? "MiB" : "KiB"}`);
    }
  });
});

describe("a large picked file", () => {
  const bytes = Uint8Array.from({ length: 4 * 1024 * 1024 + 5 }, (_, index) => (index * 31) % 251);
  const read = (signal: AbortSignal, progress: () => void = () => {}) =>
    readSelectedFilesBoundedV1([new File([bytes], "big.bin")], "dataUrl", bytes.length, { signal, progress });

  it("is encoded in quanta exactly as Buffer encodes it", async () => {
    const [opened] = await read(new AbortController().signal);
    expect(opened!.contents).toBe(`data:application/octet-stream;base64,${Buffer.from(bytes).toString("base64")}`);
  });

  it("stops encoding when cancelled after the read", async () => {
    const abort = new AbortController();
    let seen = 0;
    const pending = read(abort.signal, () => {
      if (++seen === Math.ceil(bytes.length / (256 * 1024))) setTimeout(() => abort.abort(), 0);
    });
    await expect(pending).rejects.toThrow();
  });
});

describe("the page's way out to a link", () => {
  it("opens an http address in an unrelated tab and refuses any other scheme", async () => {
    const opened: unknown[][] = [];
    const host = globalThis as { window?: unknown };
    const previous = host.window;
    host.window = { open: (...args: unknown[]) => opened.push(args) };
    try {
      const door = createWgpuPageHostIo();
      await door(JSON.stringify({ op: "open-external-url", url: "https://example.com/" }), null);
      await expect(door(JSON.stringify({ op: "open-external-url", url: "file:///etc/passwd" }), null)).rejects.toThrow("refused address");
      expect(opened).toEqual([["https://example.com/", "_blank", "noopener,noreferrer"]]);
    } finally {
      host.window = previous;
    }
  });
});

it("does not return a retained file or start the next when cancellation wins its pending handoff", async () => {
  const abort = new AbortController(), files = [file("one.bin", "one"), file("two.bin", "two")];
  const seen: string[] = []; let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const read = readSelectedFilesBoundedV1(files, "dataUrl", 8, { signal: abort.signal, progress: () => {}, reference: { above: 0, keep: async selected => { seen.push(selected.name); await held; return "retained:fixture"; } } });
  expect(seen).toEqual(["one.bin"]); abort.abort(); release();
  await expect(read).rejects.toMatchObject({ name: "AbortError" });
  expect(seen).toEqual(["one.bin"]);
});
