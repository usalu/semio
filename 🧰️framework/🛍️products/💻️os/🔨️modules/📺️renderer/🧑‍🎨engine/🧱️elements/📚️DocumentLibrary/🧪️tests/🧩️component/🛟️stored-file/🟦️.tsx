// @vitest-environment node
import { describe, expect, it } from "vitest";
import { storedDocumentFileV1 } from "../../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";

describe("saving the stored file of a drawing that does not open", () => {
  const store = (held: boolean) => ({
    read: async () => (held ? { bytes: new TextEncoder().encode("ARCHIVE"), revision: 1 } : null),
    list: async () => [{ id: "a", name: "Plan", schema: "s" }],
    references: async () => ["h"],
  }) as never;
  const text = (bytes: Uint8Array) => new TextDecoder().decode(bytes);
  it("needs the store alone, no program", async () => {
    const file = await storedDocumentFileV1(store(true), { get: async () => ({ hash: "h", mediaType: "image/png", encoding: "identity", bytes: new TextEncoder().encode("IMAGE") }) as never }, "a", "Untitled");
    expect([file.name, file.complete, text(file.bytes).includes("ARCHIVE"), text(file.bytes).includes("IMAGE")]).toEqual(["Plan", true, true, true]);
  });
  it("saves the drawing without an image that never comes, and says so", async () => {
    const file = await storedDocumentFileV1(store(true), { get: () => new Promise(() => {}) }, "a", "Untitled", 5);
    expect([file.complete, text(file.bytes).includes("ARCHIVE")]).toEqual([false, true]);
  });
  it("refuses a drawing the store cannot give, so the panel can say it", async () => {
    await expect(storedDocumentFileV1(store(false), { get: async () => undefined }, "a", "Untitled")).rejects.toThrow();
  });
});
