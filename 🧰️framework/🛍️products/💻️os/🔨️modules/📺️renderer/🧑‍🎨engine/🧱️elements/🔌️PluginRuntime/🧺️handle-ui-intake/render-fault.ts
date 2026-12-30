/** 🧯️ What a window shows while the newest render of its surface has faulted: a notice with the reason in place of the previous content, so no outdated model stays on screen. */
import { localizedTextsV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { pendingWindowUiNode, type BuiltNode } from "@semio-tech/framework";

const TEXTS = Object.freeze({
  en: { title: "This view could not be drawn", retry: "Try again", reload: "Reload", overflow: "It holds more content than one view can show." },
  de: { title: "Diese Ansicht konnte nicht gezeichnet werden", retry: "Erneut versuchen", reload: "Neu laden", overflow: "Sie enthält mehr, als eine Ansicht anzeigen kann." },
});

/** 🎛️ The controller of the notice's own actions: the shell answers them itself, no program sees them. */
export const FRAMEWORK_SURFACE_CONTROLLER_ID = "framework.surface";

const askedAnew = new Set<string>();

/** 🔁️ Asks for the surface of `body` anew: its next refresh forgets the fault it holds and shows what the program answers then. */
export function askSurfaceAnewV1(body: string): void {
  askedAnew.add(body);
}

/** 🎟️ Whether `body` was asked anew since its last refresh, answered once. */
export function takeSurfaceAnewV1(body: string): boolean {
  return askedAnew.delete(body);
}

/** 📏️ A refusal for exceeding one view's capacity, which the reconciler and the producer report as internal numbers. */
const OVERFLOW = /^Credits \{|^ui\.fixed-capacity\b/u;

/** 🪪️ The surface and reason of a render fault message `<instance>:<surface>: <fault>`, where the program may name the
 * authority that read the fault between the two (`<instance>:<surface> [reconciler g36]: <fault>`, `[producer]`). */
export function renderFaultOfV1(message: string): { readonly surfaceId: string; readonly reason: string } | null {
  const match = /^(\d+:\S+?)(?: \[[^\]]*\])?: ([\s\S]+)$/.exec(message);
  return match ? { surfaceId: match[1]!, reason: match[2]! } : null;
}

/** 🪧️ The notice body of the window or panel `body` in the language of `locale`, both for a language without texts here:
 * the reason (an exceeded capacity in words), "Try again", and after two failures in a row "Reload" as a way out. */
export function renderFaultNodeV1(locale: string, reason: string, body: string, failures = 1): BuiltNode {
  const texts = localizedTextsV1<keyof typeof TEXTS.en>(TEXTS, locale);
  const base: BuiltNode = { ...pendingWindowUiNode(), activity: "idle" };
  const line = (key: string, value: string, emphasize: boolean): BuiltNode => ({ ...base, key, component: { type: "text", value, emphasize, dataAttributes: null }, children: [] });
  const button = (name: "retry" | "reload", icon: string): BuiltNode => ({ ...base, key: name, component: { type: "button", icon, label: texts[name] }, bindings: [{ trigger: "activate", action: { scope: FRAMEWORK_SURFACE_CONTROLLER_ID, name, version: 1 }, args: { body }, capability: null }], children: [] });
  return { ...base, key: "framework.surface.render-fault", accessibility: { ...base.accessibility, live: "assertive" }, children: [line("title", texts.title, true), line("reason", OVERFLOW.test(reason) ? texts.overflow : reason, false), button("retry", "rotate-ccw"), ...(failures < 2 ? [] : [button("reload", "refresh")])] };
}
