/** 🖱️ Gives a mouse press back to the element under it. three's OrbitControls captures the pointer on its event source, which retargets the trailing pointerup and click to that source and starves every host listener below it (instance picks, the host's own release handler); its move and up listeners live on the document, so the capture is not needed. Touch and pen keep their implicit capture. */
export function releaseWorldOrbitMouseCapture(target: Pick<Element, "hasPointerCapture" | "releasePointerCapture">, event: Pick<PointerEvent, "pointerId" | "pointerType">): boolean {
  if (event.pointerType !== "mouse" || !target.hasPointerCapture(event.pointerId)) return false;
  target.releasePointerCapture(event.pointerId);
  return true;
}

/** 🛑️ Ends three's orbit gesture for a pointer it cannot hear being let go: it listens for the release on the document
 * and for the cancel on its event source, so a floating pane that keeps the event, a cancel aimed elsewhere or a window
 * that loses focus would leave the gesture running and the pose unpublished. A release that has not arrived there once its
 * dispatch is over is told to the controls as a cancel on their source. Returns the disposer.
 * <https://developer.mozilla.org/docs/Web/API/Element/pointercancel_event> */
export function endWorldOrbitPressesV1(controls: { readonly enabled: boolean }, target: HTMLElement): () => void {
  const document = target.ownerDocument;
  const view = document.defaultView!;
  const pressed = new Map<number, string>();
  const cancel = (pointerId: number) => {
    const pointerType = pressed.get(pointerId);
    if (pointerType !== undefined) target.dispatchEvent(new view.PointerEvent("pointercancel", { pointerId, pointerType }));
  };
  const press = (event: PointerEvent) => {
    if (controls.enabled) pressed.set(event.pointerId, event.pointerType);
  };
  const heard = (event: PointerEvent) => void pressed.delete(event.pointerId);
  const lift = (event: PointerEvent) => {
    if (pressed.has(event.pointerId)) view.setTimeout(cancel, 0, event.pointerId);
  };
  const blur = (event: Event) => {
    if (event.target === view) for (const pointerId of [...pressed.keys()]) cancel(pointerId);
  };
  target.addEventListener("pointerdown", press);
  target.addEventListener("pointercancel", heard);
  document.addEventListener("pointerup", heard);
  view.addEventListener("pointerup", lift, { capture: true });
  view.addEventListener("pointercancel", lift, { capture: true });
  view.addEventListener("blur", blur);
  return () => {
    target.removeEventListener("pointerdown", press);
    target.removeEventListener("pointercancel", heard);
    document.removeEventListener("pointerup", heard);
    view.removeEventListener("pointerup", lift, { capture: true });
    view.removeEventListener("pointercancel", lift, { capture: true });
    view.removeEventListener("blur", blur);
  };
}
