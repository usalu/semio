/** ⏳️ Holds a norm shell back while its components download, with progress, cancel and retry. */
import { useUiEffect as useEffect, useUiState as useState, type ReactNode } from "@semio-tech/ui-react/runtime";
import { Progress, SharedBorderPrompt } from "@semio-tech/ui-react";
import { bundledPluginCacheVersionV1, type ShellLocale } from "@semio-tech/framework";
import { downloadNormsCores, normsDownloadPercent, type NormsDownloadProgress } from "./🟦️.ts";

const TEXTS = {
  en: { loading: "Downloading Norm components", cancel: "Cancel", retry: "Try again", stopped: "The download stopped." },
  de: { loading: "Normkomponenten werden geladen", cancel: "Abbrechen", retry: "Erneut versuchen", stopped: "Der Download wurde beendet." },
} as const;

type NormsCoresProps = { readonly variant: string; readonly pluginIds: readonly string[]; readonly locale: ShellLocale; readonly children: ReactNode };

export function NormsCores(props: NormsCoresProps) {
  return <NormsCoresAttempt key={props.variant} {...props} />;
}

function NormsCoresAttempt({ variant, pluginIds, locale, children }: NormsCoresProps) {
  const [attempt, setAttempt] = useState(0);
  const [state, setState] = useState<NormsDownloadProgress | "ready" | "stopped">({ loaded: 0, total: 0 });
  const [controller, setController] = useState<AbortController | null>(null);
  useEffect(() => {
    const abort = new AbortController();
    setController(abort);
    setState({ loaded: 0, total: 0 });
    const cacheVersion = import.meta.env.PROD ? bundledPluginCacheVersionV1() : undefined;
    Promise.resolve().then(() => downloadNormsCores(document.baseURI, pluginIds, abort.signal, (progress) => { if (!abort.signal.aborted) setState(progress); }, fetch, cacheVersion))
      .then(() => { if (!abort.signal.aborted) setState("ready"); }, () => { if (!abort.signal.aborted) setState("stopped"); });
    return () => abort.abort();
  }, [variant, pluginIds, attempt]);
  if (state === "ready") return <>{children}</>;
  const text = TEXTS[locale];
  return (
    <div className="flex size-full min-h-0 flex-col items-center justify-center-safe overflow-y-auto overscroll-contain">
      {state === "stopped" ? (
        <SharedBorderPrompt alert message={text.stopped}>
          <button data-shared-border-cell="" type="button" className="min-h-6 px-single pointer-coarse:min-h-11" onClick={() => setAttempt(attempt + 1)}>{text.retry}</button>
        </SharedBorderPrompt>
      ) : (
        <SharedBorderPrompt message={<>{text.loading} ({Math.round(state.total / 1_000_000)} MB)</>}>
          <div data-shared-border-cell="" className="px-single py-1">
            <Progress label={text.loading} value={state.total > 0 ? normsDownloadPercent(state) : undefined} max={100} valueText={`${normsDownloadPercent(state)} %`} />
          </div>
          <button data-shared-border-cell="" type="button" className="min-h-6 px-single pointer-coarse:min-h-11" onClick={() => { controller?.abort(); setState("stopped"); }}>{text.cancel}</button>
        </SharedBorderPrompt>
      )}
    </div>
  );
}
