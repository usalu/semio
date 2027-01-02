import assert from "node:assert/strict";

/** 👆️ Reproduces a focus interruption with no terminal pointer event on the mounted canvas. */
export async function verifyInterruptedTouchMenuV1(canvas, scenario) {
  const result = await canvas.evaluate(async (canvas, { point, oldId, nextId, waitMs }) => {
    const rect = canvas.getBoundingClientRect();
    const x = rect.x + rect.width * point[0];
    const y = rect.y + rect.height * point[1];
    if (canvas.ownerDocument.elementFromPoint(x, y) !== canvas) throw new Error("The long press must hit the Draw canvas");
    const view = canvas.ownerDocument.defaultView;
    const contacts = new Set();
    let menus = 0;
    const observe = (event) => {
      if (event.target !== canvas || event.button !== 2) return;
      menus++;
      event.preventDefault();
      event.stopImmediatePropagation();
    };
    const contact = (type, pointerId) => {
      if (type === "pointerdown") contacts.add(pointerId);
      else contacts.delete(pointerId);
      canvas.dispatchEvent(new view.PointerEvent(type, {
        pointerId, pointerType: "touch", isPrimary: true,
        clientX: x, clientY: y, button: 0, buttons: type === "pointerdown" ? 1 : 0,
        bubbles: true, cancelable: true, composed: true,
      }));
    };
    const wait = () => new Promise(resolve => view.setTimeout(resolve, waitMs));
    view.addEventListener("contextmenu", observe, true);
    try {
      contact("pointerdown", oldId);
      view.dispatchEvent(new view.Event("blur"));
      await wait();
      const afterBlur = menus;
      contact("pointerdown", nextId);
      contact("pointerup", oldId);
      await wait();
      return { afterBlur, afterNext: menus };
    } finally {
      view.removeEventListener("contextmenu", observe, true);
      for (const id of contacts) contact("pointercancel", id);
    }
  }, scenario);
  assert.deepEqual(result, scenario.expected, "A focus interruption must suppress the retired long press and leave the next one active");
  return result;
}
