/** ⚛️ The React side of {@link ensureViewpoint}: a hook that reports whether a viewpoint can be drawn and a gate that shows a polite status in the reader's language until it can.
 *
 * @see ../🟦️.ts — the loader */
import { useEffect, useState, type ReactElement, type ReactNode } from "react";
import type { Language } from "@teaching/staffage";
import { translator } from "../../../🌐️i18n/🟦️.ts";
import { requirePreloadRecovery } from "../../../⚡️intent-preload/🟦️.ts";
import { ensureViewpoint, viewpointReady } from "../🟦️.ts";

function useViewpointPreparation(viewpoint: string) {
  const [ready, setReady] = useState(() => viewpointReady(viewpoint));
  const [failure, setFailure] = useState<{ readonly viewpoint: string; readonly error: Error } | null>(null);
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (viewpointReady(viewpoint)) return setReady(true);
    let current = true;
    setReady(false);
    void ensureViewpoint(viewpoint).then(() => current && setReady(true), (cause: unknown) => {
      if (!current) return;
      requirePreloadRecovery(cause);
      setFailure({ viewpoint, error: cause instanceof Error ? cause : new Error(String(cause)) });
    });
    return () => {
      current = false;
    };
  }, [viewpoint, attempt]);
  return { ready: ready && viewpointReady(viewpoint), error: failure?.viewpoint === viewpoint ? failure.error : null, retry: () => { setFailure(null); setAttempt((count) => count + 1); } };
}

/** 🪝️ Whether the viewpoint can be drawn; the viewer's boundary handles loading failures. */
export function useViewpointReady(viewpoint: string): boolean {
  const { ready, error } = useViewpointPreparation(viewpoint);
  if (error !== null) throw error;
  return ready;
}

/** 🚪️ Renders `children` once the viewpoint can be drawn, a busy status in the language before. */
export function ViewpointGate(props: { readonly viewpoint: string; readonly language: Language; readonly passive?: boolean; readonly children: ReactNode }): ReactElement {
  const { ready, error, retry } = useViewpointPreparation(props.viewpoint);
  const t = translator(props.language);
  if (ready) return <>{props.children}</>;
  if (error !== null) return <div role="alert" lang={props.language} title={error.message}>{t("viewpoints.failed")}{props.passive ? null : <> <button type="button" onClick={retry}>{t("action.retry")}</button></>}</div>;
  return (
    <div role="status" aria-busy="true" lang={props.language} data-loading={props.viewpoint} data-staffage-figure="">
      {t("viewpoints.loading")}
    </div>
  );
}
