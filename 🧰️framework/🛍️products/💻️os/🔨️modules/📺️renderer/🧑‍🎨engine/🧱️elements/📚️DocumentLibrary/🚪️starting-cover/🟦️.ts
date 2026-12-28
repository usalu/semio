/** 🚪️ What a person sees while the drawing of a start takes long to open and no program, worker or shell session can say it. */

/** ⏱️ Well past a normal start, which takes about a second and a half: the cover is for slow ones only and never flashes on
 * the others. */
export const STARTING_COVER_AFTER_MS_V1 = 4_000;
export const STARTING_WAYS_AFTER_MS_V1 = 20_000;

export type StartingCoverWordV1 = "openingNamed" | "openingDrawing" | "takesLong" | "openPrevious" | "saveStored" | "startNew" | "keptInList" | "noPrevious" | "unreadableStored" | "savedWithoutImages";
type Way = () => Promise<"noPrevious" | "savedWithoutImages" | undefined | void>;

export type StartingCoverPortV1 = Readonly<{ host: Document; words(word: StartingCoverWordV1): string; named: boolean; previous: Way; save: Way; fresh: Way; delay?: (milliseconds: number, then: () => void) => () => void }>;

const later = (milliseconds: number, then: () => void): (() => void) => {
  const timer = setTimeout(then, milliseconds);
  return () => clearTimeout(timer);
};

/** 🪟️ Starts the clock of one start: the sentence once the start is slow, the ways out after twenty seconds. Answers how to take it all away. */
export function startingCoverV1(port: StartingCoverPortV1): () => void {
  const delay = port.delay ?? later, cover = port.host.createElement("div"), sentence = port.host.createElement("p");
  cover.setAttribute("role", "status");
  cover.setAttribute("data-semio-starting-cover", "");
  cover.className = "flex flex-col items-center justify-center gap-double bg-background px-double text-sm";
  cover.style.cssText = "position:fixed;inset:0;z-index:2147483000";
  cover.append(sentence);
  const show = delay(STARTING_COVER_AFTER_MS_V1, () => {
    sentence.textContent = port.words(port.named ? "openingNamed" : "openingDrawing");
    port.host.body.append(cover);
  });
  const offer = delay(STARTING_WAYS_AFTER_MS_V1, () => {
    sentence.textContent = port.words("takesLong");
    for (const [word, way] of [["openPrevious", port.previous], ["saveStored", port.save], ["startNew", port.fresh]] as const) {
      const button = port.host.createElement("button");
      button.type = "button";
      button.className = "underline";
      button.textContent = port.words(word);
      button.addEventListener("click", () => {
        void way().then((said) => { if (said) sentence.textContent = port.words(said); }, (error: unknown) => {
          console.error("[os-shell] the stored drawing could not be taken", error);
          sentence.textContent = port.words("unreadableStored");
        });
      });
      cover.append(button);
    }
    const kept = port.host.createElement("p");
    kept.className = "text-muted-foreground";
    kept.textContent = port.words("keptInList");
    cover.append(kept);
  });
  return () => {
    show();
    offer();
    cover.remove();
  };
}
