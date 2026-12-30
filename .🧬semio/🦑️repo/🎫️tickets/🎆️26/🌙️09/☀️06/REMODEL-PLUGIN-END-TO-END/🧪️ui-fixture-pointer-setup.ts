import { afterEach } from "vitest";
import { cleanup } from "@testing-library/react";
class TestPointerEvent extends MouseEvent {
  readonly pointerId: number; readonly pointerType: string; readonly isPrimary: boolean;
  constructor(type: string, init: PointerEventInit = {}) { super(type, init); this.pointerId = init.pointerId ?? 0; this.pointerType = init.pointerType ?? ""; this.isPrimary = init.isPrimary ?? false; }
}
if (!globalThis.PointerEvent) Object.defineProperty(globalThis, "PointerEvent", { value: TestPointerEvent, configurable: true });
if (!Element.prototype.scrollIntoView) Element.prototype.scrollIntoView = () => {};
afterEach(cleanup);
