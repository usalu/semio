// #region 🧲️Header
/** 🪞️ The text editor host's echo pack over `✏️TextEditor/🧫️fixtures/🪞️echo-pack/🔣️.json`: an echo of the editor's own
 * keystroke must sync a byte-identical pack (the host skips it, so the canvas paints once per key, not twice — ticket
 * 26/09/23 F3 measured writer 2.08 paints per key because the buffer's lane ref rode every echo), while an echo that changes any
 * other document member, or another author's text, must reach the session; lane refs never enter the pack. Third-party oracle: Node's
 * `util.isDeepStrictEqual` judges the decoded pack against the fixture's expected synced scene document. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { isDeepStrictEqual } from "node:util";
import { describe, expect, it } from "vitest";
import { decodePackValue, isPackInteger } from "@semio-tech/framework/packs";
import type { TextEditorScene } from "@semio-tech/framework";
import { sameScenePackV1, textEditorScenePacket } from "../../📤️outbox-and-scene-packets/🟦️.ts";
import fixture from "../🧫️fixtures/🪞️echo-pack/🔣️.json";
// #endregion 🔌️Adapters

// #region 🪞️EchoPackLaws
type EchoPackCase = { readonly id: string; readonly external: boolean; readonly previous: TextEditorScene; readonly echo: TextEditorScene; readonly synced: Record<string, unknown>; readonly samePack: boolean };

/** 🔢️ The decoded scene with every exact integer read as the number the fixture writes. */
const plain = (value: unknown): unknown => isPackInteger(value) ? Number(value.value) : Array.isArray(value) ? value.map(plain) : typeof value === "object" && value !== null ? Object.fromEntries(Object.entries(value).map(([key, item]) => [key, plain(item)])) : value;

describe("🔢️ the text editor packs offsets as exact integers", () => {
  it("writes every offset and count as an integer and keeps a fraction a float", () => {
    const scene = { buffer: "a b", language: "text", tokensJson: JSON.stringify([{ start: 0, end: 1, class: "identifier" }]), extraCaretsJson: "[2]", settingsJson: JSON.stringify({ fontPx: 13.5, tabSize: 2 }) } as unknown as TextEditorScene;
    const decoded = decodePackValue(textEditorScenePacket(scene, true)) as { tokens: { start: unknown; end: unknown }[]; extraCarets: unknown[]; settings: { fontPx: unknown; tabSize: unknown } };
    for (const value of [decoded.tokens[0]!.start, decoded.tokens[0]!.end, decoded.extraCarets[0], decoded.settings.tabSize]) expect(isPackInteger(value)).toBe(true);
    expect(decoded.settings.fontPx).toBe(13.5);
  });
});

describe("🪞️ the text editor syncs an echo of its own state as a byte-identical pack (echo-pack fixture)", () => {
  it("names the fixture schema", () => expect(fixture.schema).toBe("semio.renderer.text-editor.echo-pack/v1"));
  for (const row of fixture.cases as readonly EchoPackCase[]) {
    it(row.id, () => {
      const previous = textEditorScenePacket(row.previous, row.external);
      const echo = textEditorScenePacket(row.echo, row.external);
      expect(isDeepStrictEqual(plain(decodePackValue(echo)), row.synced), `${row.id}: synced scene`).toBe(true);
      expect(sameScenePackV1(previous, echo), `${row.id}: same pack`).toBe(row.samePack);
    });
  }
});
// #endregion 🪞️EchoPackLaws
