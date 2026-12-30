/** 🚧️ Asking before another document takes the place of the one a reload of the static website would bring back.
 * @see ./🟦️.tsx
 * @see ../🧪️tests/🚧️supersede/🟦️.ts */

export type SupersedeChoiceV1 = "save" | "continue" | "cancel";

/** 💾️ How saving ended: `too-large` when the file could not be opened again. */
export type SupersedeSaveV1 = "saved" | "failed" | "too-large";

/** 🙋️ The question on screen: `failed` says why the last attempt to save did not succeed. */
export type SupersedePromptV1 = Readonly<{ name: string | null; failed: Exclude<SupersedeSaveV1, "saved"> | null; saving?: boolean; answer(choice: SupersedeChoiceV1): void; saveFile?(signal: AbortSignal): Promise<boolean> }>;

/** ⏱️ How long a replacement waits for the library to confirm the shown document before it asks. */
export const SUPERSEDE_STORE_PATIENCE_MS_V1 = 10_000;

/** 📚️ The replacement decision where the browser library keeps documents: the document stays in the list, so nothing is asked while it is stored or can be stored now. Only where
 * storing fails is the person asked, with staying, trying again and a file. */
export function librarySupersedeTargetV1(ports: Readonly<{ alive(): boolean; stored(): boolean; store(): Promise<void>; wait(milliseconds: number): Promise<unknown>; saveFile(signal: AbortSignal): Promise<boolean> }>): SupersedeTargetV1 {
  const confirmed = async (signal?: AbortSignal): Promise<boolean> => {
    if (signal?.aborted) return false;
    if (ports.stored()) return true;
    await ports.store().catch((error: unknown) => console.error("[os-shell] the document could not be stored before another takes its place", error));
    for (let waited = 0; waited < SUPERSEDE_STORE_PATIENCE_MS_V1 && !ports.stored() && !signal?.aborted; waited += 100) {
      await new Promise<void>((resolve, reject) => {
        const done = () => { signal?.removeEventListener("abort", done); resolve(); };
        signal?.addEventListener("abort", done, { once: true });
        if (signal?.aborted) done();
        else ports.wait(100).then(done, error => { signal?.removeEventListener("abort", done); reject(error); });
      });
    }
    return !signal?.aborted && ports.stored();
  };
  return Object.freeze({ name: null, alive: ports.alive, current: ports.alive, atRisk: async () => !(await confirmed()), save: async (signal?: AbortSignal) => ((await confirmed(signal)) ? "saved" : "failed"), saveFile: ports.saveFile });
}

/** 🎯️ The exact owner offered by the shell for one replacement decision. */
export type SupersedeTargetV1 = Readonly<{ name: string | null; alive(): boolean; current(): boolean | Promise<boolean>; atRisk(): Promise<boolean>; save(signal?: AbortSignal): Promise<SupersedeSaveV1>; saveFile?(signal: AbortSignal): Promise<boolean> }>;

/** 🔌️ Captures the owner once; no target means there is no document to protect. */
export type SupersedePortsV1 = Readonly<{ capture(): SupersedeTargetV1 | null | Promise<SupersedeTargetV1 | null> }>;

/** 🚦️ One gate per shell: every way to another document asks it first. */
export class SupersedeGateV1 {
  private ports: SupersedePortsV1 | null = null;
  private prompt: SupersedePromptV1 | null = null;
  private shownName: string | null = null;
  private asking: { signal: AbortSignal; cancel(): void; saving: boolean } | null = null;
  private readonly listeners = new Set<() => void>();

  /** 🏷️ The name the shell shows for its open document, which every message about that document uses. */
  naming(name: string | null): void {
    this.shownName = name;
  }

  /** 🏷️ The shown document's name, else `fallback`. */
  documentName<Fallback extends string | null>(fallback: Fallback): string | Fallback {
    return this.shownName ?? fallback;
  }

  connect(ports: SupersedePortsV1): void {
    this.ports = ports;
  }

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  };

  current = (): SupersedePromptV1 | null => this.prompt;

  /** 🛑 Cancels the current replacement when its shell retires. */
  cancel(): void {
    this.asking?.cancel();
  }

  /** 🚪️ Allows the current request once its exact document owner permits replacement. */
  async allow(externalSignal?: AbortSignal): Promise<boolean> {
    const previous = this.asking;
    if (externalSignal?.aborted || (previous !== null && (previous.saving || !previous.signal.aborted))) return false;
    const ports = this.ports;
    if (ports === null) return true;
    const controller = new AbortController(), { signal } = controller;
    const cancelRequest = () => controller.abort(externalSignal?.reason);
    const request = { signal, cancel: cancelRequest, saving: false };
    this.asking = request;
    externalSignal?.addEventListener("abort", cancelRequest, { once: true });
    if (previous !== null) this.show(null);
    const active = () => this.asking === request && !signal.aborted;
    try {
      let target: SupersedeTargetV1 | null;
      try { target = await ports.capture(); } catch { return false; }
      if (!active()) return false;
      if (target === null) return true;
      const alive = (): boolean => { try { return active() && target!.alive(); } catch { return false; } };
      const current = async (): Promise<boolean> => { try { return alive() && await target!.current() && alive(); } catch { return false; } };
      if (!await current() || !alive()) return false;
      let atRisk = true;
      try { atRisk = await target.atRisk(); } catch {}
      if (!await current() || !alive()) return false;
      if (!atRisk) return true;
      let failed: SupersedePromptV1["failed"] = null;
      for (;;) {
        const choice = await new Promise<SupersedeChoiceV1>(resolve => {
          const answer = (choice: SupersedeChoiceV1) => {
            signal.removeEventListener("abort", cancel);
            resolve(choice);
          };
          const cancel = () => answer("cancel");
          signal.addEventListener("abort", cancel, { once: true });
          if (active()) this.show({ name: this.documentName(target!.name), failed, answer, ...(target!.saveFile === undefined ? {} : { saveFile: target!.saveFile }) });
          else cancel();
        });
        if (this.asking === request && (choice !== "save" || target.saveFile === undefined)) this.show(null);
        if (choice === "cancel" || !await current() || !alive()) return false;
        if (choice === "continue") return true;
        request.saving = true;
        const hideSaving = () => { if (this.asking === request) this.show(null); };
        if (target.saveFile !== undefined) {
          signal.addEventListener("abort", hideSaving, { once: true });
          this.show({ name: this.documentName(target.name), failed, saving: true, answer: choice => { if (choice === "cancel") cancelRequest(); }, saveFile: target.saveFile });
        }
        try {
          const saved = await target.save(signal);
          if (!await current() || !alive()) return false;
          if (saved === "saved") return true;
          failed = saved;
        } catch {
          if (!await current() || !alive()) return false;
          failed = "failed";
        } finally {
          signal.removeEventListener("abort", hideSaving);
          if (target.saveFile !== undefined) hideSaving();
          request.saving = false;
        }
      }
    } finally {
      externalSignal?.removeEventListener("abort", cancelRequest);
      if (this.asking === request) { if (this.prompt?.saveFile !== undefined) this.show(null); this.asking = null; }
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
export async function supersededForNewDocumentV1(gate: SupersedeGateV1, shown: () => number | undefined, asked: number, signal?: AbortSignal): Promise<boolean> {
  return (await gate.allow(signal)) && shown() === asked;
}

export const SUPERSEDE_LABELS_V1 = {
  title: { en: "Save this document first?", de: "Dieses Dokument zuerst speichern?" },
  body: { en: "Save a file copy of “{name}” to open it again later.", de: "Speichere eine Dateikopie von „{name}“, um das Dokument später wieder zu öffnen." },
  unnamed: { en: "This drawing", de: "Diese Zeichnung" },
  failed: { en: "Saving did not succeed.", de: "Das Speichern ist nicht gelungen." },
  tooLarge: { en: "This document is too large to be saved as a file that can be opened again.", de: "Dieses Dokument ist zu groß, um als Datei gespeichert zu werden, die sich wieder öffnen lässt." },
  save: { en: "Save and continue", de: "Speichern und fortfahren" },
  discard: { en: "Continue without saving", de: "Ohne Speichern fortfahren" },
  cancel: { en: "Cancel", de: "Abbrechen" },
} as const;
