import { expect, test } from "bun:test";
import { capturePointerIfDownV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts";
test("captures live pointer and only suppresses ended pointer", () => {
 let captured = -1;
 capturePointerIfDownV1({ setPointerCapture(id: number) { captured = id; } } as Element, 7);
 expect(captured).toBe(7);
 capturePointerIfDownV1({ setPointerCapture() { throw new DOMException("ended", "NotFoundError"); } } as unknown as Element, 7);
 expect(() => capturePointerIfDownV1({ setPointerCapture() { throw new Error("other"); } } as unknown as Element, 7)).toThrow("other");
 capturePointerIfDownV1(null, 7);
});
