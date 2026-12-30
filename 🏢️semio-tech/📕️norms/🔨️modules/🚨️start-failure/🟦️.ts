/** 🚨️ A norm that does not start is said so, in English and German, with a way to try again: never a blank page. */
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };

export type NormsStartState = "starting" | "ready" | "failed";
export type NormsStartObservation = Readonly<{ ready: boolean; error: boolean; elapsedMs: number }>;

/** ⚖️ Ready wins; a reported error or too long a wait is a failed start. */
export function normsStartState({ ready, error, elapsedMs }: NormsStartObservation): NormsStartState {
  if (ready) return "ready";
  return error || elapsedMs >= schema.definitions.Policy.const.startLimitSeconds * 1000 ? "failed" : "starting";
}

export const NORMS_START_TEXTS = [
  { lang: "en", title: "This norm did not start", action: "Try again" },
  { lang: "de", title: "Diese Norm ist nicht gestartet", action: "Erneut versuchen" },
] as const;

/** 🎨️ Inline, because the page may show when no stylesheet loaded; system colours follow the reader's light or dark setting. */
export const NORMS_START_STYLES = {
  page: "position:absolute;inset:0;z-index:2147483647;box-sizing:border-box;overflow:auto;display:flex;flex-direction:column;align-items:center;justify-content:safe center;gap:2.5rem;padding:2rem 1rem;text-align:center;font:1rem/1.5 system-ui,sans-serif;background:Canvas;color:CanvasText",
  section: "max-width:32rem",
  title: "margin:0 0 1rem;font-size:1.375rem;font-weight:600;line-height:1.3",
  button: "min-height:2.75rem;padding:0.5rem 1.5rem;border:1px solid ButtonBorder;border-radius:0.5rem;background:ButtonFace;color:ButtonText;font:inherit;font-weight:600;cursor:pointer",
} as const;

/** 🪧️ Puts the message over `host` without a framework, so it also shows when the application itself did not load. */
export function showNormsStartFailure(host: HTMLElement, retry: () => void): HTMLElement {
  const main = host.ownerDocument.createElement("main");
  main.setAttribute("role", "alert");
  main.setAttribute("style", NORMS_START_STYLES.page);
  for (const text of NORMS_START_TEXTS) {
    const section = main.appendChild(host.ownerDocument.createElement("section"));
    section.lang = text.lang;
    section.setAttribute("style", NORMS_START_STYLES.section);
    const title = section.appendChild(host.ownerDocument.createElement("h1"));
    title.setAttribute("style", NORMS_START_STYLES.title);
    title.textContent = text.title;
    const button = section.appendChild(host.ownerDocument.createElement("button"));
    button.type = "button";
    button.setAttribute("style", NORMS_START_STYLES.button);
    button.textContent = text.action;
    button.addEventListener("click", retry);
  }
  host.appendChild(main);
  return main;
}
