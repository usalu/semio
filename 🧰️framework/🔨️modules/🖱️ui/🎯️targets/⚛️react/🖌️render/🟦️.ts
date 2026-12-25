//#region 🔖️Contracts
export interface UiTestQueryOptions {
  readonly name?: string | RegExp;
  readonly exact?: boolean;
}

export interface UiTestRenderResult {
  readonly container: HTMLElement;
  getByRole(role: string, options?: UiTestQueryOptions): HTMLElement;
  queryByRole(role: string, options?: UiTestQueryOptions): HTMLElement | null;
  getByText(text: string | RegExp, options?: UiTestQueryOptions): HTMLElement;
  getByTitle(title: string | RegExp, options?: UiTestQueryOptions): HTMLElement;
  rerender(node: unknown): void;
  unmount(): void;
}

export interface UiTestScreen {
  getAllByRole(role: string, options?: UiTestQueryOptions): HTMLElement[];
  getByRole(role: string, options?: UiTestQueryOptions): HTMLElement;
  queryByRole(role: string, options?: UiTestQueryOptions): HTMLElement | null;
  getByText(text: string | RegExp, options?: UiTestQueryOptions): HTMLElement;
  queryByText(text: string | RegExp, options?: UiTestQueryOptions): HTMLElement | null;
}

export interface UiTestWithin {
  getAllByText(text: string | RegExp, options?: UiTestQueryOptions): HTMLElement[];
  getByText(text: string | RegExp, options?: UiTestQueryOptions): HTMLElement;
}

export type UiTestEventInit = Readonly<Record<string, unknown>>;

/** 🎹️ The modifier keys a mouse or wheel event carries. */
export interface UiTestModifiers {
  readonly ctrlKey?: boolean;
  readonly shiftKey?: boolean;
  readonly altKey?: boolean;
  readonly metaKey?: boolean;
}

/** ⌨️ One `input` event: the value the field holds afterwards and how it got there. */
export interface UiTestInputInit {
  readonly target?: { readonly value: string };
  readonly inputType?: string;
  readonly data?: string;
  readonly isComposing?: boolean;
}

/** 🈶️ One composition step of an input method. */
export interface UiTestCompositionInit {
  readonly data?: string;
}

/** 🎡️ One wheel turn: its distances in the unit `deltaMode` names (0 pixel, 1 line, 2 page), where and with which keys. */
export interface UiTestWheelInit extends UiTestModifiers {
  readonly deltaX?: number;
  readonly deltaY?: number;
  readonly deltaZ?: number;
  readonly deltaMode?: 0 | 1 | 2;
  readonly clientX?: number;
  readonly clientY?: number;
}

/** 📋️ One paste, with what the clipboard hands out. */
export interface UiTestPasteInit {
  readonly clipboardData: { getData(format: string): string };
}
//#endregion 🔖️Contracts

//#region 🔌️TestingLibraryAdapter
import { act as testingAct, cleanup as testingCleanup, fireEvent as testingFireEvent, render as testingRender, screen as testingScreen, waitFor as testingWaitFor, within as testingWithin } from "@testing-library/react";

/** 🔌️ jsdom ships no `PointerEvent`, and the adapter below picks its constructor by event-type name — so
 * without this every `pointerDown`/`pointerMove`/`pointerUp`/`pointerCancel` degrades to a bare `Event`
 * that carries no `button`, `clientX`/`clientY` or `pointerId`. A host that opens a gesture on
 * `event.button === 0` then reads `undefined` and silently takes no press, so a pointer-driven law reads
 * green while proving nothing. Registered once, only when the environment genuinely lacks the class. */
function installPointerEventClass(): void {
  const view = globalThis as { PointerEvent?: unknown; MouseEvent?: typeof MouseEvent };
  if (view.PointerEvent !== undefined || view.MouseEvent === undefined) return;
  class TestPointerEvent extends view.MouseEvent {
    readonly pointerId: number;
    readonly pointerType: string;
    readonly isPrimary: boolean;
    readonly pressure: number;
    constructor(type: string, init: MouseEventInit & { readonly pointerId?: number; readonly pointerType?: string; readonly isPrimary?: boolean; readonly pressure?: number } = {}) {
      super(type, init);
      this.pointerId = init.pointerId ?? 1;
      this.pointerType = init.pointerType ?? "mouse";
      this.isPrimary = init.isPrimary ?? true;
      this.pressure = init.pressure ?? 0;
    }
  }
  view.PointerEvent = TestPointerEvent;
}
installPointerEventClass();

/** 🧪️ Renders a UI fixture behind the repository-owned DOM-test boundary. */
export function render(node: unknown): UiTestRenderResult {
  const result = testingRender(node as Parameters<typeof testingRender>[0]);
  return {
    container: result.container,
    getByRole: (role, options) => result.getByRole(role, options as Parameters<typeof result.getByRole>[1]),
    queryByRole: (role, options) => result.queryByRole(role, options as Parameters<typeof result.queryByRole>[1]),
    getByText: (value, options) => result.getByText(value, options as Parameters<typeof result.getByText>[1]),
    getByTitle: (value, options) => result.getByTitle(value, options as Parameters<typeof result.getByTitle>[1]),
    rerender: (next) => result.rerender(next as Parameters<typeof result.rerender>[0]),
    unmount: result.unmount,
  };
}

/** 🧹 Unmounts every UI fixture registered through the active DOM-test environment. */
export function cleanup(): void {
  testingCleanup();
}

/** 🎯️ Every node a semantic DOM event may be dispatched at. A host that installs its pointer
 * listeners on `window` — the only way a drag keeps receiving moves after the pointer leaves the
 * surface — can only be driven from the window, so the boundary names the window and the document
 * alongside the element rather than forcing a caller to reach past it. */
type UiTestEventTarget = Element | Document | Window;

/** 🔥️ Dispatches owned semantic DOM events without exposing the underlying test adapter. */
export const fireEvent = {
  change(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.change(target, init);
  },
  input(target: UiTestEventTarget, init?: UiTestInputInit): boolean {
    return testingFireEvent.input(target, init);
  },
  select(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.select(target, init);
  },
  compositionStart(target: UiTestEventTarget, init?: UiTestCompositionInit): boolean {
    return testingFireEvent.compositionStart(target, init);
  },
  compositionUpdate(target: UiTestEventTarget, init?: UiTestCompositionInit): boolean {
    return testingFireEvent.compositionUpdate(target, init);
  },
  compositionEnd(target: UiTestEventTarget, init?: UiTestCompositionInit): boolean {
    return testingFireEvent.compositionEnd(target, init);
  },
  paste(target: UiTestEventTarget, init?: UiTestPasteInit): boolean {
    return testingFireEvent.paste(target, init);
  },
  wheel(target: UiTestEventTarget, init?: UiTestWheelInit): boolean {
    return testingFireEvent.wheel(target, init);
  },
  /** 🎒️ `init` carries the modifier state a selection law turns on — a click boundary that dropped it
   * could only ever prove the unmodified `replace` branch. */
  click(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.click(target, init);
  },
  contextMenu(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.contextMenu(target, init);
  },
  doubleClick(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.doubleClick(target, init);
  },
  dragOver(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.dragOver(target, init);
  },
  dragStart(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.dragStart(target, init);
  },
  drop(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.drop(target, init);
  },
  /** 🖱️ `Stepper`'s +/− buttons drive a press-and-hold from `onMouseDown`/`onMouseUp`, never `click`,
   * so a law about what one bump dispatches has to play the same two events a browser does. */
  mouseDown(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.mouseDown(target, init);
  },
  mouseUp(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.mouseUp(target, init);
  },
  mouseLeave(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.mouseLeave(target, init);
  },
  mouseEnter(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.mouseEnter(target, init);
  },
  /** 🔢️ A numeric entry commits on the blur boundary (pointer away, Tab, or `Enter`, which blurs), so a
   * law about "one action per committed value, not one per keystroke" has to play focus and blur too. */
  focus(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.focus(target, init);
  },
  blur(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.blur(target, init);
  },
  keyDown(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.keyDown(target, init);
  },
  keyUp(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.keyUp(target, init);
  },
  pointerDown(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.pointerDown(target, init);
  },
  pointerMove(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.pointerMove(target, init);
  },
  pointerUp(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.pointerUp(target, init);
  },
  pointerCancel(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.pointerCancel(target, init);
  },
  /** 💬️ A hover hint opens on a hovering pointer entering and closes on it leaving (`pointerType` tells a mouse from a
   * touch), so a law about what a hover reveals plays these two events, never a click. */
  pointerEnter(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.pointerEnter(target, init);
  },
  pointerLeave(target: UiTestEventTarget, init?: UiTestEventInit): boolean {
    return testingFireEvent.pointerLeave(target, init);
  },
};

/** 🔎️ Provides owned document-level semantic queries. */
export const screen: UiTestScreen = {
  getAllByRole: (role, options) => [...testingScreen.getAllByRole(role, options as Parameters<typeof testingScreen.getAllByRole>[1])],
  getByRole: (role, options) => testingScreen.getByRole(role, options as Parameters<typeof testingScreen.getByRole>[1]),
  queryByRole: (role, options) => testingScreen.queryByRole(role, options as Parameters<typeof testingScreen.queryByRole>[1]),
  getByText: (value, options) => testingScreen.getByText(value, options as Parameters<typeof testingScreen.getByText>[1]),
  queryByText: (value, options) => testingScreen.queryByText(value, options as Parameters<typeof testingScreen.queryByText>[1]),
};

/** 🧫️ Scopes owned semantic queries to one fixture subtree. */
export function within(container: HTMLElement): UiTestWithin {
  const queries = testingWithin(container);
  return {
    getAllByText: (value, options) => [...queries.getAllByText(value, options as Parameters<typeof queries.getAllByText>[1])],
    getByText: (value, options) => queries.getByText(value, options as Parameters<typeof queries.getByText>[1]),
  };
}

/** ⏳ Repeats an assertion until it succeeds or the owned UI-test deadline expires. */
export async function waitFor(assertion: () => void | Promise<void>, timeoutMs = 1_000): Promise<void> {
  await testingWaitFor(assertion, { timeout: timeoutMs });
}

/** ⚛️ Flushes one UI update transaction; an async update resolves once its awaited work and every update it scheduled have committed. */
export function act(update: () => Promise<void>): Promise<void>;
export function act(update: () => void): void;
export function act(update: () => void | Promise<void>): void | Promise<void> {
  return testingAct(update);
}
//#endregion 🔌️TestingLibraryAdapter
