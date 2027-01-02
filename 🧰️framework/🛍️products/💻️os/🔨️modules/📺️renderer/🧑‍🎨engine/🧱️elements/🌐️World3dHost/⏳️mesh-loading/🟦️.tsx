import { Progress, SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";
import { WorldStatusRow, worldStatusActionClass } from "../🪟️status-rail/🟦️.tsx";
import { Component, Suspense, type ReactNode, createContext, useCallback, useContext, useLayoutEffect, useRef, useState, useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import { WorldMeshHttpStatusError } from "../🌐️http-mesh-transfer/🟦️.ts";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { worldMeshDownloadProgress, type WorldMeshProgress } from "./📏️progress/🟦️.ts";
import type { WorldMeshLoading, WorldMeshOutcome } from "./🟦️.ts";

export const WorldMeshLoadingContext = createContext<WorldMeshLoading | null>(null);

const meshLoadingTexts = {
  en: "Loading meshes",
  de: "Netze werden geladen",
} as const;

const meshFailedTexts = {
  en: "Mesh loading failed",
  de: "Netze konnten nicht geladen werden",
} as const;

const meshRetryTexts = {
  en: "Retry mesh loading",
  de: "Netze erneut laden",
} as const;

const meshCancelledTexts = { en: "Mesh loading stopped", de: "Laden der Netze gestoppt" };
const meshCancelTexts = { en: "Cancel mesh loading", de: "Laden der Netze abbrechen" };
const meshResumeTexts = { en: "Resume mesh loading", de: "Laden der Netze fortsetzen" };

function WorldMeshReport({ url, outcome, action }: {
  readonly url: string;
  readonly outcome: WorldMeshOutcome;
  readonly action?: () => void;
}) {
  const loading = useContext(WorldMeshLoadingContext);
  useLayoutEffect(() => loading?.enter(url, outcome), [loading, url, outcome]);
  useLayoutEffect(() => {
    if (action) return loading?.offerAction(outcome === "cancelled" ? "resume" : "cancel", action);
  }, [loading, outcome, action]);
  return null;
}

type MeshFaultProps = {
  readonly url: string;
  readonly resetCache: (url: string) => void;
  readonly children: ReactNode;
};
class MeshFaultBoundary extends Component<MeshFaultProps & { readonly loading: WorldMeshLoading | null }, { failed: boolean }> {
  state = { failed: false };
  private retireRetry: (() => void) | undefined;

  static getDerivedStateFromError() { return { failed: true }; }

  componentDidCatch() {
    const { loading, url, resetCache } = this.props;
    this.retireRetry?.();
    this.retireRetry = loading?.offerRetry(url, {
      resetCache: () => resetCache(url),
      restart: () => this.setState({ failed: false }),
    });
  }

  componentWillUnmount() { this.retireRetry?.(); }

  render() {
    return this.state.failed ? <WorldMeshReport url={this.props.url} outcome="failed" /> : this.props.children;
  }
}

type MeshAssetProps = MeshFaultProps & {
  readonly retainSource?: (url: string) => (() => void) | undefined;
  readonly canCancelSource?: (url: string) => boolean;
  readonly fallback?: ReactNode;
  readonly openSource?: (url: string) => { readonly ready: Promise<unknown>; readonly release: () => void } | undefined;
};

const subscribeIdle = () => () => {};
const neverPaused = () => false;

/** 🛟️ Confines failures and carries a World source's pause across the canvas handover. */
export function WorldMeshAsset(props: MeshAssetProps) {
  return <WorldMeshSource key={props.url} {...props} />;
}

function WorldMeshSource(props: MeshAssetProps) {
  const { url, fallback } = props;
  const loading = useContext(WorldMeshLoadingContext);
  const readPaused = useCallback(() => loading?.sourcePaused(url) ?? false, [loading, url]);
  const paused = useSyncExternalStore(loading?.subscribe ?? subscribeIdle, readPaused, neverPaused);
  useLayoutEffect(() => loading?.holdSource(url), [loading, url]);
  const cancel = useCallback(() => loading?.setSourcePaused(url, true), [loading, url]);
  const resume = useCallback(() => loading?.setSourcePaused(url, false), [loading, url]);
  if (paused) return <><WorldMeshReport url={url} outcome="cancelled" action={resume} />{fallback}</>;
  return <WorldMeshAttempt {...props} cancel={cancel} />;
}

function WorldMeshAttempt({ url, children, resetCache, retainSource, canCancelSource, fallback, openSource, cancel }: MeshAssetProps & { readonly cancel: () => void }) {
  const loading = useContext(WorldMeshLoadingContext);
  const [generation, setGeneration] = useState(0);
  const [sourceState, setSourceState] = useState<"pending" | "ready" | "failed">(openSource ? "pending" : "ready");
  useLayoutEffect(() => {
    if (!openSource) return;
    let active = true;
    const source = openSource(url);
    if (!source) { setSourceState("ready"); return; }
    setSourceState("pending");
    void source.ready.then(() => { if (active) setSourceState("ready"); }, error => { if (active) setSourceState(error instanceof WorldMeshHttpStatusError ? "failed" : "ready"); });
    return () => { active = false; source.release(); };
  }, [url, openSource, generation]);
  useLayoutEffect(() => {
    if (sourceState !== "failed") return;
    return loading?.offerRetry(url, { resetCache: () => resetCache(url), restart: () => { setSourceState("pending"); setGeneration(value => value + 1); } });
  }, [sourceState, loading, resetCache, url]);
  useLayoutEffect(() => retainSource?.(url), [retainSource, url]);
  if (sourceState === "failed") return <><WorldMeshReport url={url} outcome="failed" />{fallback}</>;
  if (sourceState === "pending") return <><WorldMeshReport url={url} outcome="pending" action={canCancelSource?.(url) ? cancel : undefined} />{fallback}</>;
  return (
    <MeshFaultBoundary url={url} resetCache={resetCache} loading={loading}>
      <Suspense fallback={<><WorldMeshReport url={url} outcome="pending" action={canCancelSource?.(url) ? cancel : undefined} />{fallback}</>}>
        {children}
      </Suspense>
    </MeshFaultBoundary>
  );
}

/** 📣️ Announces unresolved mesh sources while leaving the viewport interactive. */
const idleProgress: WorldMeshProgress = { subscribe: () => () => {}, revision: () => 0, active: () => undefined };

export function WorldMeshLoadingPane({ loading, progress = idleProgress, locale }: {
  readonly loading: WorldMeshLoading;
  readonly progress?: WorldMeshProgress;
  readonly locale?: string;
}) {
  const { pending, failed, cancelled, canCancel } = useSyncExternalStore(loading.subscribe, loading.getSnapshot, loading.getSnapshot);
  useSyncExternalStore(progress.subscribe, progress.revision, idleProgress.revision);
  const bytes = pending ? worldMeshDownloadProgress(loading.pendingSources(), progress.active) : undefined;
  const label = localizedLabelTextV1(meshLoadingTexts, locale ?? "");
  const cancelledFocus = useRef<HTMLButtonElement | null>(null);
  const resumeButton = useRef<HTMLButtonElement | null>(null);
  const resumedFocus = useRef<HTMLButtonElement | null>(null);
  const cancelButton = useRef<HTMLButtonElement | null>(null);
  useLayoutEffect(() => {
    if (!cancelledFocus.current || pending > 0 || cancelled === 0) return;
    const origin = cancelledFocus.current;
    cancelledFocus.current = null;
    if (document.activeElement === document.body || document.activeElement === origin) resumeButton.current?.focus();
  }, [pending, cancelled]);
  useLayoutEffect(() => {
    if (!resumedFocus.current || cancelled > 0 || pending === 0 || !canCancel) return;
    const origin = resumedFocus.current;
    resumedFocus.current = null;
    if (document.activeElement === document.body || document.activeElement === origin) cancelButton.current?.focus();
  }, [pending, cancelled, canCancel]);
  return (
    <>
      {pending > 0 ? (
        <WorldStatusRow data-slot="world-mesh-loading" data-pending-meshes={pending}>
          <SharedBorderRow orientation="vertical" framed={false} data-shared-border-cell="" className="min-w-0 flex-1">
            <SharedBorderRowCell role="status">{label}</SharedBorderRowCell>
            <Progress label={label} value={bytes?.read} max={bytes?.total} />
          </SharedBorderRow>
          {canCancel && <button ref={cancelButton} type="button" data-shared-border-cell="" className={worldStatusActionClass} onClick={(event) => { cancelledFocus.current = document.activeElement === event.currentTarget ? event.currentTarget : null; loading.cancelPending(); }}>
            {localizedLabelTextV1(meshCancelTexts, locale ?? "")}
          </button>}
        </WorldStatusRow>
      ) : <div role="status" data-slot="world-mesh-loading" data-pending-meshes={0} className="sr-only" />}
      {cancelled > 0 ? (
        <WorldStatusRow data-slot="world-mesh-cancelled" data-cancelled-meshes={cancelled}>
          <SharedBorderRowCell role="status" className="flex-1">{localizedLabelTextV1(meshCancelledTexts, locale ?? "")}</SharedBorderRowCell>
          <button ref={resumeButton} type="button" data-shared-border-cell="" className={worldStatusActionClass} onClick={(event) => { resumedFocus.current = document.activeElement === event.currentTarget ? event.currentTarget : null; loading.resumeCancelled(); }}>
            {localizedLabelTextV1(meshResumeTexts, locale ?? "")}
          </button>
        </WorldStatusRow>
      ) : <div role="status" data-slot="world-mesh-cancelled" data-cancelled-meshes={0} className="sr-only" />}
      {failed > 0 ? (
        <WorldStatusRow data-slot="world-mesh-failed" data-failed-meshes={failed}>
          <SharedBorderRowCell role="alert" className="flex-1">{localizedLabelTextV1(meshFailedTexts, locale ?? "")}</SharedBorderRowCell>
          <button type="button" data-shared-border-cell="" className={worldStatusActionClass} onClick={loading.retryFailed}>
            {localizedLabelTextV1(meshRetryTexts, locale ?? "")}
          </button>
        </WorldStatusRow>
      ) : <div role="alert" data-slot="world-mesh-failed" data-failed-meshes={0} className="sr-only" />}
    </>
  );
}
