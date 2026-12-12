/** 🖱️ Drives trusted Chrome pointer and wheel input from the authored browser vectors. */
import { validateJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./chrome-input.schema.json";

const buttons = ["left", "middle", "right"] as const;
type Button = 0 | 1 | 2;
type MouseButton = { button: typeof buttons[number] };
type Move = { type: "pointerMove"; x: number; y: number; duration?: number };
type ButtonAction = { type: "pointerDown" | "pointerUp"; button: Button };
type Scroll = { type: "scroll"; x: number; y: number; deltaX: number; deltaY: number; duration?: number };
type InputSource = { type: "pointer"; actions: (Move | ButtonAction)[] } | { type: "wheel"; actions: Scroll[] };
type ChromeMouse = {
  move(x: number, y: number): Promise<void>;
  down(options: MouseButton): Promise<void>;
  up(options: MouseButton): Promise<void>;
  wheel(x: number, y: number): Promise<void>;
};

/** 🔎️ Checks an entire gesture before sending its first effect to Chrome. */
export function readProcessChromeInput(encoded: string): InputSource {
  let input: unknown;
  try { input = JSON.parse(encoded); } catch { throw new Error("Invalid authored Chrome input"); }
  if (validateJsonSchemaSubset(schema, input).length) throw new Error("Invalid authored Chrome input");
  const [source] = input as [InputSource];
  if (source.type === "pointer") {
    const pressed = new Set<Button>();
    for (const action of source.actions) {
      if (action.type === "pointerMove") continue;
      if (action.type === "pointerDown") {
        if (pressed.has(action.button)) throw new Error("Chrome input button is already pressed");
        pressed.add(action.button);
      } else if (!pressed.delete(action.button)) {
        throw new Error("Chrome input button was not pressed");
      }
    }
    if (pressed.size) throw new Error("Unreleased Chrome input button");
  }
  return source;
}

/** 🎛️ Uses browser mouse actions so hover, drag, orbit and wheel events are trusted. */
export async function driveProcessChromeInput(encoded: string, mouse: ChromeMouse, wait: (duration: number) => Promise<void>): Promise<void> {
  const { actions } = readProcessChromeInput(encoded);
  for (const action of actions) {
    switch (action.type) {
      case "pointerDown": await mouse.down({ button: buttons[action.button] }); break;
      case "pointerUp": await mouse.up({ button: buttons[action.button] }); break;
      case "pointerMove":
        await mouse.move(action.x, action.y);
        if (action.duration) await wait(action.duration);
        break;
      case "scroll":
        await mouse.move(action.x, action.y);
        await mouse.wheel(action.deltaX, action.deltaY);
        if (action.duration) await wait(action.duration);
        break;
    }
  }
}

/** ⌨️ Translates authored arrow and modifier keys into Playwright names. */
export function processChromeKey(key: string): string {
  switch (key) {
    case "\uE012": return "ArrowLeft";
    case "\uE014": return "ArrowRight";
    default: return key.replace(/^Mod\+/u, "ControlOrMeta+");
  }
}

/** 🛬 Requires the World fixture's trusted browser event evidence. */
export function requireProcessChromeWorldDrop(trustedEvents: readonly string[]): { transport: "native"; trustedEvents: readonly string[] } {
  if (!trustedEvents.includes("drop")) throw new Error("World timeline drag did not produce a trusted drop");
  return { transport: "native", trustedEvents };
}
