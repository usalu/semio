globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} } as typeof ResizeObserver;
if (!globalThis.PointerEvent) globalThis.PointerEvent = class extends MouseEvent { readonly pointerType: string; constructor(type: string, init: PointerEventInit = {}) { super(type, init); this.pointerType = init.pointerType ?? ""; } } as typeof PointerEvent;
