import type { BrowserStoreV1 } from "../../../../../🏪️store/🌐️browser-store/🟦️.ts";

/** 🚪️ What a person sees while the drawing of a start takes long to open and no program, worker or shell session can say it. */

/** ⏱️ Well past a normal start, which takes about a second and a half: the cover is for slow ones only and never flashes on
 * the others. */
export const STARTING_COVER_AFTER_MS_V1 = 4_000;
export const STARTING_WAYS_AFTER_MS_V1 = 20_000;

export type StartingCoverWordV1 = "openingNamed" | "openingDrawing" | "takesLong" | "openPrevious" | "saveStored" | "startNew" | "keptInList" | "noPrevious" | "unreadableStored" | "savedWithoutImages" | "cancelOpening" | "cancelling" | "openingProgressExtent" | "openingProgressWork";
type Way = () => Promise<"noPrevious" | "savedWithoutImages" | undefined | void>;

export type StartingCoverPortV1 = Readonly<{ host: Document; locale: string; words(word: StartingCoverWordV1, values?: Readonly<Record<string, string>>): string; named: boolean; recovery?: Readonly<{ previous: Way; save: Way; fresh: Way }>; cancel(): void; delay?: (milliseconds: number, then: () => void) => () => void }>;

const later = (milliseconds: number, then: () => void): (() => void) => {
  const timer = setTimeout(then, milliseconds);
  return () => clearTimeout(timer);
};

/** 🪟️ Starts the clock of one start: the sentence once the start is slow, the ways out after twenty seconds. Answers how to take it all away. */
export function startingCoverV1(port: StartingCoverPortV1): (() => void) & { progress(status: { completed: number; total: number }): void; preview(bytes: Uint8Array | null): void } {
  const delay = port.delay ?? later, cover = port.host.createElement("div"), sentence = port.host.createElement("p");
  cover.setAttribute("role", "status");
  cover.setAttribute("data-semio-starting-cover", "");
  cover.className = "flex flex-col items-center justify-center gap-double bg-background px-double text-sm";
  cover.style.cssText = "position:fixed;inset:0;z-index:2147483000";
  const progress = port.host.createElement("progress"), count = port.host.createElement("p"), cancel = port.host.createElement("button");
  count.setAttribute("data-semio-starting-progress-count", "");
  count.hidden = true;
  let cancelling = false, ended = false, previewUrl: string | null = null;
  const preview = (bytes: Uint8Array | null): void => {
    cover.querySelector("[data-semio-starting-preview]")?.remove();
    if (previewUrl !== null) URL.revokeObjectURL(previewUrl);
    previewUrl = null;
    if (ended || cancelling || bytes === null || ![137,80,78,71,13,10,26,10].every((byte, index) => bytes[index] === byte)) return;
    const image = port.host.createElement("img");
    let address: string;
    try { address = URL.createObjectURL(new Blob([bytes as Uint8Array<ArrayBuffer>], { type: "image/png" })); } catch { return; }
    previewUrl = address; image.src = address; image.alt = ""; image.setAttribute("data-semio-starting-preview", "");
    image.className = "max-h-48 max-w-full object-contain"; image.onerror = () => { if (previewUrl === address) preview(null); };
    cover.prepend(image);
  };
  progress.setAttribute("aria-label", port.words("openingDrawing"));
  cancel.type = "button";
  cancel.setAttribute("data-semio-starting-cancel", "");
  cancel.textContent = port.words("cancelOpening");
  cancel.addEventListener("click", () => {
    if (cancelling) return;
    cancelling = true;
    preview(null);
    sentence.textContent = port.words("cancelling");
    count.hidden = true;
    for (const button of cover.querySelectorAll("button")) button.disabled = true;
    port.cancel();
  });
  cover.append(sentence, progress, count, cancel);
  const show = delay(STARTING_COVER_AFTER_MS_V1, () => {
    if (!cancelling) sentence.textContent = port.words(port.named ? "openingNamed" : "openingDrawing");
    port.host.body.append(cover);
  });
  const offer = delay(STARTING_WAYS_AFTER_MS_V1, () => {
    if (cancelling) return;
    sentence.textContent = port.words("takesLong");
    const { recovery } = port;
    if (recovery === undefined) return;
    for (const [word, way] of [["openPrevious", recovery.previous], ["saveStored", recovery.save], ["startNew", recovery.fresh]] as const) {
      const button = port.host.createElement("button");
      button.type = "button";
      button.className = "underline";
      button.textContent = port.words(word);
      button.addEventListener("click", () => {
        if (cancelling) return;
        for (const action of cover.querySelectorAll("button")) if (action !== cancel || word !== "openPrevious") action.disabled = true;
        void way().then((said) => { if (said) sentence.textContent = port.words(said); }, (error: unknown) => {
          console.error("[os-shell] the stored drawing could not be taken", error);
          sentence.textContent = port.words("unreadableStored");
        }).finally(() => { if (!cancelling) for (const action of cover.querySelectorAll("button")) action.disabled = false; });
      });
      cover.append(button);
    }
    const kept = port.host.createElement("p");
    kept.className = "text-muted-foreground";
    kept.textContent = port.words("keptInList");
    cover.append(kept);
  });
  return Object.assign(() => {
    ended = true;
    preview(null);
    show();
    offer();
    cover.remove();
  }, { preview, progress: (status: { completed: number; total: number }) => {
    if (cancelling) return;
    const finite = Number.isFinite(status.completed) && status.completed >= 0;
    const format = (value: number) => Math.floor(value).toLocaleString(port.locale);
    if (Number.isFinite(status.total) && status.total > 0 && finite) {
      progress.max = status.total; progress.value = Math.max(0, Math.min(status.completed, status.total));
      count.textContent = port.words("openingProgressExtent", {done: format(Math.min(status.completed, status.total)), total: format(status.total)}); count.hidden = false;
    } else {
      progress.removeAttribute("value");
      count.hidden = !finite || status.completed <= 0;
      if (!count.hidden) count.textContent = port.words("openingProgressWork", {done: format(status.completed)});
    }
  } });
}


/** 🖼️ Watches only a thumbnail proven to match the archive being opened; a changed head withdraws the old image immediately. */
export function watchStartingPreviewV1(store: Pick<BrowserStoreV1, "subscribe"> & Readonly<{ thumbnailForArchive(id: string, archive: Uint8Array): Promise<Uint8Array | null> }>, id: string, archive: Uint8Array, signal: AbortSignal, show: (bytes: Uint8Array | null) => void): () => void {
  let live = true, revision = 0;
  const refresh = () => {
    if (!live || signal.aborted) return;
    const turn = ++revision;
    show(null);
    if (!live || signal.aborted) return;
    void store.thumbnailForArchive(id, archive).then(bytes => { if (live && !signal.aborted && revision === turn) show(bytes); }).catch(() => {});
  };
  const stop = store.subscribe(change => { if (change.id === id) refresh(); }, { local: true });
  const dispose = () => { if (!live) return; live = false; revision++; signal.removeEventListener("abort", dispose); stop(); show(null); };
  signal.addEventListener("abort", dispose, { once: true });
  if (signal.aborted) dispose(); else refresh();
  return dispose;
}
