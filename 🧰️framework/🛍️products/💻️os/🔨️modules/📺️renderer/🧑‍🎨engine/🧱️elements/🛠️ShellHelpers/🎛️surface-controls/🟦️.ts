type SurfaceControlEvent = { stopPropagation(): void };
const stop = (event: SurfaceControlEvent): void => event.stopPropagation();
const context = (event: SurfaceControlEvent & { preventDefault(): void }): void => { event.preventDefault(); event.stopPropagation(); };

/** 🎛️ Keeps control gestures from reaching the scene beneath them. */
export const surfaceControlProps = Object.freeze({ "data-surface-control": "", onPointerDown: stop, onPointerMove: stop, onPointerUp: stop, onPointerCancel: stop, onClick: stop, onDoubleClick: stop, onWheel: stop, onContextMenu: context });
