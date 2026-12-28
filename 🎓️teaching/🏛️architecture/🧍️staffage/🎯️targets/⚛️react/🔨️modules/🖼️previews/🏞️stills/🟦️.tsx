/** 🏞️ A card's picture without its asset: the still of the plain elevation, then the axonometric one over it. Where no still is served the given live preview stands instead.
 * @see ../../../🌐️vite/🏞️stills/🟦️.ts — draws and serves the stills */
import { useEffect, useRef, useState, type ReactElement, type ReactNode } from "react";
import type { CategoryId, View } from "@teaching/staffage";
import { cn } from "../../🪟️chrome/🟦️.tsx";
import { previewProgress } from "../📊️progress/🟦️.ts";

/** 🔗️ The address of a still. */
export const stillUrl = (category: CategoryId, asset: string, viewpoint: "elevation" | "axonometric", view: View): string => `${import.meta.env?.BASE_URL ?? "/"}staffage-stills/${category}/${asset}/${viewpoint}-${view}.svg`;

type Turn = { readonly rank: number; readonly start: () => void };

const waiting: Turn[] = [];
const running = new Set<Turn>();
const MAX_STILL_REQUESTS = 4;

function advance(): void {
  while (running.size < MAX_STILL_REQUESTS && waiting.length > 0) {
    let best = 0;
    for (const [index, turn] of waiting.entries()) if (turn.rank > waiting[best]!.rank) best = index;
    const turn = waiting.splice(best, 1)[0]!;
    running.add(turn);
    turn.start();
  }
}

/** 🚦️ Queues a load within the request limit. Higher ranks go first, equal ones in the order asked. */
export function takeStillTurn(rank: number, start: () => void): () => void {
  const turn: Turn = { rank, start };
  waiting.push(turn);
  queueMicrotask(advance);
  return () => {
    const at = waiting.indexOf(turn);
    if (at >= 0) waiting.splice(at, 1);
    running.delete(turn);
    queueMicrotask(advance);
  };
}

function useStill(url: string, rank: number, held: boolean): { readonly src: string | undefined; readonly loaded: boolean; readonly failed: boolean; readonly load: () => void; readonly fail: () => void } {
  const [state, setState] = useState<{ readonly url: string; readonly step: "waiting" | "asking" | "loaded" | "failed" }>({ url, step: "waiting" });
  const step = state.url === url ? state.step : "waiting";
  const request = useRef<{ readonly url: string; readonly release: () => void } | null>(null);
  const settle = (next: "loaded" | "failed"): void => {
    if (request.current?.url !== url) return;
    request.current.release();
    setState({ url, step: next });
  };
  useEffect(() => () => {
    if (request.current?.url !== url) return;
    request.current.release();
    request.current = null;
  }, [url]);
  useEffect(() => {
    if (held || request.current?.url === url) return;
    let started = false;
    const release = takeStillTurn(rank, () => {
      started = true;
      request.current = { url, release };
      setState({ url, step: "asking" });
    });
    return () => {
      if (!started) release();
    };
  }, [url, rank, held]);
  return { src: step === "asking" || step === "loaded" ? url : undefined, loaded: step === "loaded", failed: step === "failed", load: () => settle("loaded"), fail: () => settle("failed") };
}

/** 🏞️ The still of an asset, fitted to its box. `tracked` counts it in the progress line of the previews, which can stop and resume it. */
export function AssetStill(props: { readonly category: CategoryId; readonly asset: string; readonly view: View; readonly fallback: ReactNode; readonly tracked?: boolean; readonly className?: string }): ReactElement {
  const { category, asset, view } = props;
  const [held, setHeld] = useState(false);
  const progress = useRef<{ drawn: () => void; stop: () => void } | null>(null);
  useEffect(() => {
    if (!props.tracked) return;
    setHeld(false);
    const mark = previewProgress.track({ hold: () => setHeld(true), resume: () => setHeld(false) });
    progress.current = mark;
    return () => {
      mark.stop();
      progress.current = null;
    };
  }, [category, asset, view, props.tracked]);
  const plain = useStill(stillUrl(category, asset, "elevation", view), 1, held);
  const full = useStill(stillUrl(category, asset, "axonometric", view), 0, held || (!plain.loaded && !plain.failed));
  useEffect(() => {
    if (full.loaded || (full.failed && plain.loaded)) progress.current?.drawn();
    if (full.failed && plain.failed) progress.current?.stop();
  }, [full.loaded, full.failed, plain.loaded, plain.failed]);
  if (plain.failed && full.failed) return <>{props.fallback}</>;
  return (
    <div aria-hidden="true" data-preview={asset} data-still={full.loaded ? "axonometric" : plain.loaded ? "elevation" : "waiting"} className={cn("relative h-full min-h-0 w-full overflow-hidden", !plain.loaded && !full.loaded && "animate-pulse motion-reduce:animate-none", props.className)}>
      {plain.src === undefined || full.loaded ? null : <img key={plain.src} alt="" src={plain.src} onLoad={plain.load} onError={plain.fail} className="absolute inset-0 h-full w-full object-contain p-single" />}
      {full.src === undefined ? null : <img key={full.src} alt="" src={full.src} onLoad={full.load} onError={full.fail} className={cn("absolute inset-0 h-full w-full object-contain p-single", !full.loaded && "invisible")} />}
    </div>
  );
}
