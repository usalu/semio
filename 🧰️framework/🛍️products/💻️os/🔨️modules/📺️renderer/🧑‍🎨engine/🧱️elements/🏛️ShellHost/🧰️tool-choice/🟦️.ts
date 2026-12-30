/** 🎫️ A private release mark survives dispatch without entering the application payload. */
export const RELEASE_MARK_V1 = Symbol("semio.canvas.release");

/** 🎹️ A keyboard shortcut selects its utility without toggling it off. */
export const KEY_SELECTS_V1 = Symbol("semio.shell.tool-key");

const MAX_DELIVERED_RELEASES = 64;
let physicalInputOrder = 0;

/** 👆️ Records the physical order before input waits in a dispatch queue. */
export function nextCanvasInputOrderV1(): number {
  return ++physicalInputOrder;
}

type WindowChoiceV1 = { utility: string; chosenAt: number; releasedAt: number };

/** 🧰️ Orders physical releases and utility choices for the windows of one mounted shell. */
export function createToolChoiceV1() {
  const windows = new Map<string, WindowChoiceV1>();
  const releases = new Map<number, number>();

  const forWindow = (windowId: string): WindowChoiceV1 => {
    const held = windows.get(windowId);
    if (held) return held;
    const opened = { utility: "", chosenAt: 0, releasedAt: 0 };
    windows.set(windowId, opened);
    return opened;
  };

  return {
    released(windowId: string): number {
      const mark = nextCanvasInputOrderV1();
      forWindow(windowId).releasedAt = mark;
      return mark;
    },
    delivers(inputSeq: number, mark: number): void {
      releases.set(inputSeq, mark);
      if (releases.size > MAX_DELIVERED_RELEASES) releases.delete(releases.keys().next().value!);
    },
    releasePrecedes(inputSeq: number, mark: number): boolean | undefined {
      const release = releases.get(inputSeq);
      return release === undefined ? undefined : release < mark;
    },
    chose(windowId: string, utility: string): void {
      const record = forWindow(windowId);
      record.utility = utility;
      record.chosenAt = nextCanvasInputOrderV1();
    },
    meant(windowId: string): string {
      const record = windows.get(windowId);
      return record && record.chosenAt > record.releasedAt ? record.utility : "";
    },
    outdated(windowId: string, utility: string, inputSeq: number): boolean {
      const release = releases.get(inputSeq);
      const record = windows.get(windowId);
      return release !== undefined && record !== undefined && record.chosenAt > release && record.utility !== utility;
    },
    retireWindows(retired: (windowId: string) => boolean): void {
      for (const windowId of windows.keys()) if (retired(windowId)) windows.delete(windowId);
    },
  };
}

export type ToolChoiceV1 = ReturnType<typeof createToolChoiceV1>;
const shells = new WeakMap<object, ToolChoiceV1>();

/** 🪪️ Returns the tool-choice owner of this shell scope. */
export function toolChoiceForShellV1(scope: object): ToolChoiceV1 {
  const held = shells.get(scope);
  if (held) return held;
  const opened = createToolChoiceV1();
  shells.set(scope, opened);
  return opened;
}

const appToolChoices = new WeakMap<object, number>();

/** 🖱️ Records the latest accepted tool choice for this app instance's register. */
export function noteAppToolChoiceV1(register: object, inputSeq: number): void {
  if (inputSeq > (appToolChoices.get(register) ?? -1)) appToolChoices.set(register, inputSeq);
}

/** ⏳️ Tests whether the author chose again after the input this effect answers. */
export function appToolAnswerIsOvertakenV1(register: object, answeredSeq: number | null): boolean {
  return answeredSeq !== null && answeredSeq < (appToolChoices.get(register) ?? -1);
}
