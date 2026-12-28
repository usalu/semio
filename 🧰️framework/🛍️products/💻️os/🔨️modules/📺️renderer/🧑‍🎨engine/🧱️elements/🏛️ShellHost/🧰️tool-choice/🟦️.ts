/** 🎫️ A private release mark survives dispatch without entering the application payload. */
export const RELEASE_MARK_V1 = Symbol("semio.canvas.release");

const releases = new WeakMap<object, Map<number, number>>();
const INPUTS_HELD = 64;
let order = 0;

/** 👆️ Timestamp a physical release or utility choice before delayed answers arrive. */
export function nextCanvasInputOrderV1(): number {
  return ++order;
}

/** 🧷️ Associate a queued release with the sequence issued by its own shell. */
export function noteCanvasReleaseV1(shell: object, inputSeq: number, mark: number): void {
  const inputs = releases.get(shell) ?? new Map<number, number>();
  inputs.set(inputSeq, mark);
  if (inputs.size > INPUTS_HELD) inputs.delete(inputs.keys().next().value!);
  releases.set(shell, inputs);
}

/** ⏳️ Whether the input was physically released before the latest choice in this window. */
export function canvasReleasePrecedesV1(shell: object, inputSeq: number, choice: number): boolean | undefined {
  const release = releases.get(shell)?.get(inputSeq);
  return release === undefined ? undefined : release < choice;
}
