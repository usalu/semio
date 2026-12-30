import { afterEach, expect, it } from 'vitest';

const base = `${process.cwd()}/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`;
const { canvasFitKeyScopeV1, canvasSpaceHeldV1, trackCanvasSpaceV1 } = await import(`${base}/📐️Canvas2dHost/🧭️navigation/🟦️.ts`);
const { editorCanvasOwnsKey } = await import(`${base}/⌨️editor-input/🟦️.ts`);
await import(`${base}/🌐️World3dHost/🎞️rig/🟦️.tsx`);
afterEach(() => { document.body.innerHTML = ''; });

it('keeps canvas keys with the focused surface and out of controls or composition', () => {
  document.body.innerHTML = '<div id="one" tabindex="0"><canvas tabindex="0"></canvas><input><button>action</button></div><div id="two" tabindex="0"><canvas tabindex="0"></canvas></div>';
  const one = document.querySelector<HTMLElement>('#one')!;
  const two = document.querySelector<HTMLElement>('#two')!;
  const canvas = one.querySelector('canvas')!;
  const field = one.querySelector('input')!;
  const button = one.querySelector('button')!;
  const releases = [trackCanvasSpaceV1(() => one), trackCanvasSpaceV1(() => two)];
  const send = (target: Element, composing = false) => {
    const event = new KeyboardEvent('keydown', { bubbles: true, cancelable: true, key: ' ', code: 'Space', isComposing: composing });
    target.dispatchEvent(event);
    return event;
  };
  try {
    canvas.focus();
    const event = send(canvas);
    expect(editorCanvasOwnsKey(one, event)).toBe(true);
    expect(editorCanvasOwnsKey(two, event)).toBe(false);
    expect(canvasSpaceHeldV1(canvas)).toBe(true);
    window.dispatchEvent(new KeyboardEvent('keyup', { key: ' ' }));
    for (const target of [field, button]) {
      target.focus();
      expect(editorCanvasOwnsKey(one, send(target))).toBe(false);
      expect(canvasSpaceHeldV1(canvas)).toBe(false);
    }
    canvas.focus();
    expect(editorCanvasOwnsKey(one, send(canvas, true))).toBe(false);
    const fit = new KeyboardEvent('keydown', { bubbles: true, code: 'Digit1', key: '!', shiftKey: true });
    canvas.dispatchEvent(fit);
    expect(canvasFitKeyScopeV1(fit, one)).toBe('all');
    expect(canvasFitKeyScopeV1(fit, two)).toBeNull();
  } finally { releases.forEach(stop => stop()); }
});
