/** 🚪️ Decides before any download whether this browser can run the site, and says so in English and German. */
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };

export type NormsGateVerdict = "open" | "unsupported" | "low-memory";
export type NormsGateProbe = Readonly<{ jspi: boolean; decompression: boolean; deviceMemoryGiB?: number }>;

/** 🔎️ What the running browser offers. */
export function normsGateProbe(scope: typeof globalThis = globalThis): NormsGateProbe {
  const wasm = scope.WebAssembly as unknown as { Suspending?: unknown; promising?: unknown } | undefined;
  return { jspi: typeof wasm?.Suspending === "function" && typeof wasm.promising === "function", decompression: typeof scope.DecompressionStream === "function", deviceMemoryGiB: (scope.navigator as { deviceMemory?: number } | undefined)?.deviceMemory };
}

/** ⚖️ A missing capability blocks, little memory only warns, unknown memory passes. */
export function normsGateVerdict(probe: NormsGateProbe): NormsGateVerdict {
  if (!probe.jspi || !probe.decompression) return "unsupported";
  return probe.deviceMemoryGiB !== undefined && probe.deviceMemoryGiB < schema.definitions.Policy.const.minimumDeviceMemoryGiB ? "low-memory" : "open";
}

export const NORMS_GATE_TEXTS = {
  unsupported: [
    { lang: "en", title: "This browser cannot run semio Norms", body: "The norm checks need WebAssembly JSPI. Use a current Chrome or Edge (137 or newer), Firefox (153 or newer) or Safari (27 or newer), best on a desktop computer. Nothing has been downloaded." },
    { lang: "de", title: "Dieser Browser kann semio Normen nicht ausführen", body: "Die Normprüfungen brauchen WebAssembly JSPI. Verwenden Sie ein aktuelles Chrome oder Edge (ab 137), Firefox (ab 153) oder Safari (ab 27), am besten am Desktop-Computer. Es wurde nichts heruntergeladen." },
  ],
  "low-memory": [
    { lang: "en", title: "This device has little memory", body: "A norm module needs several hundred megabytes of memory and may fail here. A desktop computer is recommended.", action: "Continue anyway" },
    { lang: "de", title: "Dieses Gerät hat wenig Arbeitsspeicher", body: "Ein Normmodul braucht mehrere hundert Megabyte Arbeitsspeicher und kann hier scheitern. Ein Desktop-Computer wird empfohlen.", action: "Trotzdem fortfahren" },
  ],
} as const;

/** 🗣️ Reads each part in its own language. */
function appendTranslations(parent: HTMLElement, texts: readonly { lang: string; value: string }[]): void {
  texts.forEach(({ lang, value }, index) => {
    if (index) parent.append(" · ");
    const span = parent.appendChild(parent.ownerDocument.createElement("span"));
    span.lang = lang;
    span.textContent = value;
  });
}

/** 🪧️ Renders the notice into `root`; resolves when the visitor continues, never for an unsupported browser. */
export function showNormsGateNotice(root: HTMLElement, verdict: Exclude<NormsGateVerdict, "open">): Promise<void> {
  return new Promise((resolve) => {
    const main = root.ownerDocument.createElement("main");
    main.setAttribute("aria-labelledby", "norms-gate-title");
    main.setAttribute("style", "box-sizing:border-box;max-width:38rem;margin:0 auto;padding:2rem 1rem;font:1rem/1.5 system-ui,sans-serif;overflow:auto;height:100%");
    const notice = main.appendChild(root.ownerDocument.createElement("div"));
    notice.setAttribute("role", "alert");
    const heading = notice.appendChild(root.ownerDocument.createElement("h1"));
    heading.id = "norms-gate-title";
    appendTranslations(heading, NORMS_GATE_TEXTS[verdict].map(({ lang, title }) => ({ lang, value: title })));
    for (const { lang, body } of NORMS_GATE_TEXTS[verdict]) {
      const paragraph = notice.appendChild(root.ownerDocument.createElement("p"));
      paragraph.lang = lang;
      paragraph.textContent = body;
    }
    if (verdict === "low-memory") {
      const button = main.appendChild(root.ownerDocument.createElement("button"));
      button.type = "button";
      appendTranslations(button, NORMS_GATE_TEXTS[verdict].map(({ lang, action }) => ({ lang, value: action })));
      button.addEventListener("click", () => resolve(), { once: true });
    }
    root.replaceChildren(main);
  });
}
