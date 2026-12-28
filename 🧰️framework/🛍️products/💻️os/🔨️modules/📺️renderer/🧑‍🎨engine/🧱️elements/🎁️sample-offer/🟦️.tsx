/** 🎁️ The first-screen offer of a distribution's samples over an untouched document: fetch with progress and cancel, then hand over to the normal import path. */
import { localizedLabelTextV1, localizedTextsV1 } from "../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { Button } from "@semio-tech/ui-react";
import { useEffect, useId, useRef, useState } from "../⚛️react-port/🟦️.ts";
import { FloatingPane } from "../🏛️ShellHost/🧱️notice-bands/🟦️.tsx";
import { fetchSampleFilesV1, readSampleManifestV1, type SampleV1, type ShellSamplesPortV1 } from "./🟦️.ts";

const WORDS = {
  en: { heading: "No photos of your own yet? Try a sample.", own: "Your own photos and videos stay on this device.", open: "Try a sample", close: "Close", cancel: "Cancel", loading: "Downloading", failed: "The sample could not be loaded. Check the connection and try again.", minutes: (count: number) => `Reconstruction takes about ${count} min on a desktop computer.` },
  de: { heading: "Noch keine eigenen Fotos? Probieren Sie ein Beispiel.", own: "Eigene Fotos und Videos bleiben auf diesem Gerät.", open: "Beispiel ausprobieren", close: "Schließen", cancel: "Abbrechen", loading: "Wird heruntergeladen", failed: "Das Beispiel konnte nicht geladen werden. Verbindung prüfen und erneut versuchen.", minutes: (count: number) => `Die Rekonstruktion dauert auf einem Desktop-Rechner etwa ${count} Min.` },
} as const;

/** 🎁️ Props: `hand` receives the fetched files of the chosen sample. */
export function SampleOfferV1({ port, locale, hand }: Readonly<{ port: ShellSamplesPortV1; locale: string; hand: (sample: SampleV1, files: File[]) => Promise<void> }>) {
  const { en: { minutes: english, ...en }, de: { minutes: german, ...de } } = WORDS;
  const words = { ...localizedTextsV1<keyof typeof en>({ en, de }, locale), minutes: (count: number) => localizedLabelTextV1({ en: english(count), de: german(count) }, locale) };
  const [open, setOpen] = useState(true);
  const [failed, setFailed] = useState(false);
  const [loading, setLoading] = useState<Readonly<{ received: number; total: number }> | null>(null);
  const transfer = useRef<AbortController | null>(null);
  const headingId = useId();
  useEffect(() => () => transfer.current?.abort(), []);
  const samples = readSampleManifestV1(port.manifest);
  if (samples.length === 0) return null;
  const choose = async (sample: SampleV1): Promise<void> => {
    transfer.current?.abort();
    const current = transfer.current = new AbortController();
    setFailed(false);
    try {
      const files = await fetchSampleFilesV1(sample, port.url, { signal: current.signal, progress: (received, total) => setLoading({ received, total }) });
      current.signal.throwIfAborted();
      setOpen(false);
      await hand(sample, files);
    } catch (error) {
      if (!current.signal.aborted) {
        console.warn("[os-shell] sample failed", sample.id, error);
        setFailed(true);
        setOpen(true);
      }
    } finally {
      if (transfer.current === current) setLoading(null);
    }
  };
  const percent = loading === null ? 0 : Math.round((100 * loading.received) / Math.max(1, loading.total));
  return (
    <>
      {open ? (
        <FloatingPane data-semio-sample-offer="" data-semio-floating-pane="sample-offer" role="region" aria-labelledby={headingId} className="left-1/2 top-1/2 z-20 max-h-[80vh] w-[26rem] max-w-[92vw] -translate-x-1/2 -translate-y-1/2 text-sm" scrollClassName="flex flex-col gap-single px-double py-double">
          <p id={headingId} className="m-0 text-base">{words.heading}</p>
          {loading === null ? (
            samples.map((sample) => (
              <button key={sample.id} type="button" data-semio-sample={sample.id} className="flex min-h-11 flex-col items-start border px-3 py-2 text-left hover:bg-muted" onClick={() => void choose(sample)}>
                <span>{localizedLabelTextV1(sample.title, locale)}</span>
                <span className="text-xs opacity-70">{localizedLabelTextV1(sample.detail, locale)}</span>
                {sample.minutes === undefined ? null : <span className="text-xs opacity-70">{words.minutes(sample.minutes)}</span>}
              </button>
            ))
          ) : (
            <div role="status" aria-live="polite" className="flex flex-col gap-2">
              <span>{`${words.loading} ${percent} %`}</span>
              <progress className="w-full" value={loading.received} max={loading.total} aria-label={words.loading} />
              <Button icon="x" type="button" variant="outline" data-semio-sample-cancel="" onClick={() => { transfer.current?.abort(); setLoading(null); }}>{words.cancel}</Button>
            </div>
          )}
          {failed ? <p role="alert" className="m-0">{words.failed}</p> : null}
          <p className="m-0 text-xs opacity-70">{words.own}</p>
          {loading === null ? <Button icon="x" type="button" variant="ghost" data-semio-sample-close="" onClick={() => setOpen(false)}>{words.close}</Button> : null}
        </FloatingPane>
      ) : (
        <Button icon="arrow-right" type="button" variant="outline" className="fixed bottom-[calc(var(--footer-band-height)*2)] left-1/2 z-20 -translate-x-1/2" data-semio-sample-offer="" data-semio-sample-open="" onClick={() => setOpen(true)}>{words.open}</Button>
      )}
    </>
  );
}
