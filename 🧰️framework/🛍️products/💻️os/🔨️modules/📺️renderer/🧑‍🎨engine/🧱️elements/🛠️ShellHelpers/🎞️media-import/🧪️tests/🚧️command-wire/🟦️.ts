/** 🧪️ Content that cannot fit a program's command wire is refused before it is sent, with a sentence in both languages. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { COMMAND_WIRE_CONTENT_BYTES, commandWireMarkupBytesV1, exceedsCommandWireV1 } from "../../command-wire.ts";
import { planDroppedFilesV1 } from "../../../../🏛️ShellHost/🛬️natural-file-drop/🧩️placement/🟦️.ts";
import { documentTransferNoticeTextV1 } from "../../../🧾️transfer-checkin-tutorial/🟦️.ts";

const root = new URL("../../../../../../../", import.meta.url);
const guest = readFileSync(new URL("🔌️plugin/📜️declaration/👷️job/🎮️command/🧬️op-binary/🦀️.rs", root), "utf8");
const dataUrl = (bytes: number) => `data:image/jpeg;base64,${Buffer.alloc(bytes, 7).toString("base64")}`;

describe("command wire", () => {
  test("the shell's bound stays under the wire the guest declares", () => {
    const declared = Number(/RUNTIME_COMMAND_WIRE_MAXIMUM:usize=([\d_]+)/.exec(guest)![1]!.replaceAll("_", ""));
    expect(COMMAND_WIRE_CONTENT_BYTES).toBeLessThan(declared);
    expect(declared - COMMAND_WIRE_CONTENT_BYTES).toBeGreaterThanOrEqual(1024);
  });
  test("a small picture is sent, a photograph and a large drawing are not", () => {
    expect(exceedsCommandWireV1("draw", dataUrl(40_000))).toBe(false);
    for (const content of [dataUrl(72_000), dataUrl(5_000_000), "<svg>" + " ".repeat(140_000), "ü".repeat(40_000)]) expect(exceedsCommandWireV1("draw", content)).toBe(true);
  });
  /** 🧷️ These four are listed because each declares a command bridge with a larger wire for its own imports (`OriginalActionCommandBridge` in its editor);
   * a program joins the list only when it declares one, never to get past the refusal. */
  test("a program with its own wider command wire decides for itself", () => {
    for (const program of ["raster", "flow", "block", "animate"]) expect(exceedsCommandWireV1(program, dataUrl(5_000_000))).toBe(false);
  });
  test("one import action with its own wider wire leaves the other apps of its program bounded", () => {
    expect(exceedsCommandWireV1("stdio-mesh", dataUrl(5_000_000), "gltfImportFiles")).toBe(false);
    for (const action of [undefined, "importSnapshot"]) expect(exceedsCommandWireV1("stdio-mesh", dataUrl(5_000_000), action)).toBe(true);
    expect(exceedsCommandWireV1("draw", dataUrl(5_000_000), "gltfImportFiles")).toBe(true);
    for (const action of ["importAsset", "replaceAsset"]) expect(exceedsCommandWireV1("shooting", dataUrl(193_512), action)).toBe(false);
    expect(exceedsCommandWireV1("shooting", dataUrl(193_512), "importSnapshot")).toBe(true);
    for (const action of ["importMeshFile", "importPaintTexture"]) expect(exceedsCommandWireV1("lowpoly", dataUrl(8 * 1024 * 1024), action)).toBe(false);
    for (const action of [undefined, "importSnapshot", "exportMesh"]) expect(exceedsCommandWireV1("lowpoly", dataUrl(72_000), action)).toBe(true);
  });
  test("exactly the bound is sent and one byte above it is refused, unless the program has its own wire", () => {
    for (const unit of ["x", "ü"]) {
      const width = new TextEncoder().encode(unit).length;
      const most = unit.repeat(COMMAND_WIRE_CONTENT_BYTES / width);
      expect(Buffer.byteLength(most)).toBe(COMMAND_WIRE_CONTENT_BYTES);
      expect(exceedsCommandWireV1("draw", most)).toBe(false);
      expect(exceedsCommandWireV1("draw", `${most}x`)).toBe(true);
      expect(exceedsCommandWireV1("raster", `${most}x`, "importPngFile")).toBe(false);
    }
    for (const content of [dataUrl(12_000_000), JSON.stringify({ layers: "x".repeat(5_000_000) }), `<svg>${" ".repeat(5_000_000)}</svg>`]) expect(exceedsCommandWireV1("raster", content, "importPngFile")).toBe(false);
  });
  test("the sentence names the file and the limit", () => {
    expect(documentTransferNoticeTextV1("import-command-limit", "photo.jpg", "en")).toBe("“photo.jpg” is too large for this preview (limit about 48 KB). Nothing was imported.");
    expect(documentTransferNoticeTextV1("import-command-limit", "photo.jpg", "de")).toBe("„photo.jpg“ ist für diese Vorschau zu groß (Grenze etwa 48 KB). Nichts wurde importiert.");
    for (const locale of ["en", "de"]) expect(documentTransferNoticeTextV1("paste-command-limit", "", locale)).toContain("48 KB");
  });
});

describe("dropped files above the wire", () => {
  const point = { x: 10, y: 10 };
  const measure = async () => ({ width: 10, height: 10 });
  const svg = (bytes: number, name: string) => new File([`<svg xmlns="http://www.w3.org/2000/svg">${" ".repeat(bytes)}</svg>`], name, { type: "image/svg+xml" });
  test("a small SVG file is pasted as markup, a large one takes the file route", async () => {
    const bound = commandWireMarkupBytesV1("draw");
    expect((await planDroppedFilesV1([svg(1_000, "a.svg")], point, measure, true, bound)).map((step) => step.kind)).toEqual(["paste"]);
    for (const bytes of [140_000, 10_000_000]) expect((await planDroppedFilesV1([svg(bytes, "b.svg")], point, measure, true, bound)).map((step) => step.kind)).toEqual(["import"]);
  });
  test("a program with its own wire keeps one paste", async () => {
    expect((await planDroppedFilesV1([svg(140_000, "c.svg")], point, measure, true, commandWireMarkupBytesV1("flow"))).map((step) => step.kind)).toEqual(["paste"]);
  });
});
