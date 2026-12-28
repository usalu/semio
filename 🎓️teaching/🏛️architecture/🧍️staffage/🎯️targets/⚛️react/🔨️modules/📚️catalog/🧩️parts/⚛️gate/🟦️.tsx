/** 🚦️ Holds synchronous consumers until their asset volumes are complete. */
import { useEffect, useRef, useState, type ReactElement, type ReactNode } from "react";
import type { Asset, Language } from "@teaching/staffage";
import { assetVolumesReady, ensureAssetVolumes } from "../🧱️asset.ts";

/** 🚦️ Loads a set of scales with visible progress, cancellation and retry. */
export function AssetVolumesGate({ asset, scales, language, children }: { readonly asset: Asset; readonly scales: readonly number[]; readonly language: Language; readonly children: ReactNode }): ReactElement {
  const key = scales.join(",");
  const [attempt, setAttempt] = useState(0);
  const [state, setState] = useState<{ readonly status: "loading" | "cancelled" | "failed"; readonly fraction: number }>({ status: "loading", fraction: 0 });
  const job = useRef<AbortController | null>(null);
  const ready = assetVolumesReady(asset, scales);
  useEffect(() => {
    if (assetVolumesReady(asset, scales)) return;
    const controller = new AbortController();
    let live = true;
    job.current = controller;
    setState({ status: "loading", fraction: 0 });
    void ensureAssetVolumes(asset, scales, { signal: controller.signal, progress: (fraction) => { if (live) setState({ status: "loading", fraction }); } }).then(
      () => { if (live) setState({ status: "loading", fraction: 1 }); },
      () => { if (live) setState({ status: controller.signal.aborted ? "cancelled" : "failed", fraction: 0 }); },
    );
    return () => { live = false; controller.abort(); if (job.current === controller) job.current = null; };
  }, [asset, key, attempt]);
  if (ready) return <>{children}</>;
  const title = language === "de" ? "Modellgeometrie wird geladen" : "Loading model geometry";
  const status = state.status === "cancelled" ? (language === "de" ? "Laden abgebrochen" : "Loading cancelled") : state.status === "failed" ? (language === "de" ? "Geometrie konnte nicht geladen werden" : "Could not load geometry") : title;
  return <div role="status" aria-live="polite" aria-busy={state.status === "loading"} data-volume-loading=""><span>{status}</span>{state.status === "loading" ? <><progress aria-label={title} max={1} value={state.fraction} /><button type="button" onClick={() => job.current?.abort()}>{language === "de" ? "Abbrechen" : "Cancel"}</button></> : <button type="button" onClick={() => setAttempt((value) => value + 1)}>{language === "de" ? "Erneut versuchen" : "Retry"}</button>}</div>;
}
