/** 🚧️ Asking before another document takes the place of the one a reload of the static website would bring back.
 * @see ./🟦️.tsx
 * @see ../🧪️tests/🚧️supersede/🟦️.ts */

export type SupersedeChoiceV1 = "save" | "continue" | "cancel";

/** 💾️ How saving ended: `too-large` when the file could not be opened again. */
export type SupersedeSaveV1 = "saved" | "failed" | "too-large";

/** 🙋️ The question on screen: `failed` says why the last attempt to save did not succeed. */
export type SupersedePromptV1 = Readonly<{ name: string | null; failed: Exclude<SupersedeSaveV1, "saved"> | null; answer(choice: SupersedeChoiceV1): void }>;

/** 🔌️ What the shell lends: the document at risk (`null` when nothing would be lost; a rejection counts as at risk) and the lossless save, `saved` once the file was handed to the browser. */
export type SupersedePortsV1 = Readonly<{ document(): Promise<Readonly<{ name: string | null }> | null>; save(): Promise<SupersedeSaveV1> }>;

/** 🚦️ One gate per shell: every way to another document asks it first. */
export class SupersedeGateV1 {
  private ports: SupersedePortsV1 | null = null;
  private prompt: SupersedePromptV1 | null = null;
  private asking = false;
  private readonly listeners = new Set<() => void>();

  connect(ports: SupersedePortsV1): void {
    this.ports = ports;
  }

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  };

  current = (): SupersedePromptV1 | null => this.prompt;

  /** 🚪️ `true` to go on. A second request while the question is open is refused. */
  async allow(): Promise<boolean> {
    if (this.asking) return false;
    const ports = this.ports;
    if (ports === null) return true;
    this.asking = true;
    try {
      const document = await ports.document().catch(() => ({ name: null }));
      if (document === null) return true;
      let failed: SupersedePromptV1["failed"] = null;
      for (;;) {
        const choice = await new Promise<SupersedeChoiceV1>((answer) => this.show({ name: document.name, failed, answer }));
        this.show(null);
        if (choice !== "save") return choice === "continue";
        const saved = await ports.save().catch(() => "failed" as const);
        if (saved === "saved") return true;
        failed = saved;
      }
    } finally {
      this.asking = false;
    }
  }

  private show(prompt: SupersedePromptV1 | null): void {
    this.prompt = prompt;
    for (const listener of this.listeners) listener();
  }
}

const gates = new WeakMap<object, SupersedeGateV1>();

/** 🔑️ The gate of the shell that owns `shell`. */
export function supersedeGateV1(shell: object): SupersedeGateV1 {
  const gate = gates.get(shell) ?? new SupersedeGateV1();
  gates.set(shell, gate);
  return gate;
}

/** 📄️ Whether File ▸ New may replace the shown document: the gate agrees and the shell still shows the instance the person asked to replace. */
export async function supersededForNewDocumentV1(gate: SupersedeGateV1, shown: () => number | undefined, asked: number): Promise<boolean> {
  return (await gate.allow()) && shown() === asked;
}

export const SUPERSEDE_LABELS_V1 = {
  title: { en: "Save this document first?", de: "Dieses Dokument zuerst speichern?" },
  body: { en: "“{name}” will no longer be reachable after a reload. Save it as a file first?", de: "„{name}“ ist nach dem Neuladen nicht mehr erreichbar. Zuerst als Datei speichern?" },
  unnamed: { en: "This drawing", de: "Diese Zeichnung" },
  failed: { en: "Saving did not succeed.", de: "Das Speichern ist nicht gelungen." },
  tooLarge: { en: "This document is too large to be saved as a file that can be opened again.", de: "Dieses Dokument ist zu groß, um als Datei gespeichert zu werden, die sich wieder öffnen lässt." },
  save: { en: "Save and continue", de: "Speichern und fortfahren" },
  discard: { en: "Continue without saving", de: "Ohne Speichern fortfahren" },
  cancel: { en: "Cancel", de: "Abbrechen" },
} as const;
