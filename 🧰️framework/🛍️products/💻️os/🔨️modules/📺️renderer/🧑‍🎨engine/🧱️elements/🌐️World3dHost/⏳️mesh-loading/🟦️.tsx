import { Progress, SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";
import { WorldStatusRow, worldStatusActionClass } from "../🪟️status-rail/🟦️.tsx";
import { Component, Suspense, type ReactNode, createContext, useCallback, useContext, useLayoutEffect, useState, useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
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
};

/** 🛟️ Confines a mesh load failure and scopes cancellation to the current source and World. */
export function WorldMeshAsset(props: MeshAssetProps) {
  return <WorldMeshAttempt key={props.url} {...props} />;
}

function WorldMeshAttempt({ url, children, resetCache, retainSource, canCancelSource, fallback }: MeshAssetProps) {
  const loading = useContext(WorldMeshLoadingContext);
  const [cancelled, setCancelled] = useState(false);
  const cancel = useCallback(() => setCancelled(true), []);
  const resume = useCallback(() => setCancelled(false), []);
  useLayoutEffect(() => {
    if (!cancelled) return retainSource?.(url);
  }, [retainSource, url, cancelled]);
  if (cancelled) return <><WorldMeshReport url={url} outcome="cancelled" action={resume} />{fallback}</>;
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
  return (
    <>
      {pending > 0 ? (
        <WorldStatusRow data-slot="world-mesh-loading" data-pending-meshes={pending}>
          <SharedBorderRow orientation="vertical" framed={false} data-shared-border-cell="" className="min-w-0 flex-1">
            <SharedBorderRowCell role="status">{label}</SharedBorderRowCell>
            <Progress label={label} value={bytes?.read} max={bytes?.total} />
          </SharedBorderRow>
          {canCancel && <button type="button" data-shared-border-cell="" className={worldStatusActionClass} onClick={loading.cancelPending}>
            {localizedLabelTextV1(meshCancelTexts, locale ?? "")}
          </button>}
        </WorldStatusRow>
      ) : <div role="status" data-slot="world-mesh-loading" data-pending-meshes={0} className="sr-only" />}
      {cancelled > 0 ? (
        <WorldStatusRow data-slot="world-mesh-cancelled" data-cancelled-meshes={cancelled}>
          <SharedBorderRowCell role="status" className="flex-1">{localizedLabelTextV1(meshCancelledTexts, locale ?? "")}</SharedBorderRowCell>
          <button type="button" data-shared-border-cell="" className={worldStatusActionClass} onClick={loading.resumeCancelled}>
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
