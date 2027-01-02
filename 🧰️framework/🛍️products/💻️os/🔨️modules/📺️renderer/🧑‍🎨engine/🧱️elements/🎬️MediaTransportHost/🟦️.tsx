import { localeLanguageV1 } from "../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent, type ReactElement } from "../⚛️react-port/🟦️.ts";
import { MEDIA_TRANSPORT_EXTENSION_ID, formatMediaTime, mediaKeyCommand, mediaTimeValueText, parseMediaTransportProps, seekedMediaPosition, trimValueForSelection, type MediaTransportProps } from "@semio-tech/plugin-window-kits/media";
import { collectMediaTransportBytes, mediaPlaybackLabelsV1, type MediaTransportPort } from "@semio-tech/framework-os/modules/renderer/engine/media/lifecycle";
import { useMediaTransportOwner } from "./🔗️owner-scope/🟦️.tsx";

import { SharedBorderRow } from "@semio-tech/ui-react";
import { HostActivity } from "../⏳️HostActivity/🟦️.tsx";
export { MEDIA_TRANSPORT_EXTENSION_ID };

export type { MediaTransportPort } from "@semio-tech/framework-os/modules/renderer/engine/media/lifecycle";

type MediaTransportRun = { cancelRequested: boolean };

type TransportState =
  | { readonly kind: "loading"; readonly percent?: number; readonly detail: string }
  | { readonly kind: "cancelling" }
  | { readonly kind: "ready"; readonly url: string; readonly mimeType: string }
  | { readonly kind: "cancelled" }
  | { readonly kind: "unsupported"; readonly detail: string }
  | { readonly kind: "failed"; readonly detail: string };

function parseProps(value: unknown): MediaTransportProps | null {
  try {
    return parseMediaTransportProps(value);
  } catch {
    return null;
  }
}

function invalidContractLabel(value: unknown): string {
  const locale = typeof value === "object" && value !== null && "locale" in value ? (value as { readonly locale?: unknown }).locale : null;
  const language = typeof locale === "string" ? localeLanguageV1(locale) : null;
  if (language === "de") return "Ungültiger Medienvertrag.";
  if (language === "en") return "Invalid media contract.";
  return `${MEDIA_TRANSPORT_EXTENSION_ID} · invalid-contract`;
}

/** 🎬️ Owns one revision-bound media export and a real browser audio/video element. */
export function MediaTransportHost({ value, nodeId, nodeKey }: { readonly value: unknown; readonly nodeId: string | number; readonly nodeKey: string }): ReactElement {
  const owner = useMediaTransportOwner();
  const props = useMemo(() => parseProps(value), [value]);
  const mediaRef = useRef<HTMLMediaElement>(null);
  const hostRef = useRef<HTMLDivElement>(null);
  const restoreFocus = useRef(false);
  const [attempt, setAttempt] = useState(0);
  const runRef = useRef<MediaTransportRun | null>(null);
  const objectUrlRef = useRef<string | null>(null);
  const [state, setState] = useState<TransportState>(() => props ? { kind: props.capability.status === "unsupported" ? "unsupported" : "loading", detail: props.capability.reason ?? "" } : { kind: "failed", detail: invalidContractLabel(value) });
  const [positionMs, setPositionMs] = useState(props?.positionMs ?? 0);
  const [durationMs, setDurationMs] = useState<number | null>(props?.durationMs ?? null);
  const [selection, setSelection] = useState<[number, number] | null>(props?.selectionStartMs != null && props.selectionEndMs != null ? [props.selectionStartMs, props.selectionEndMs] : null);
  const [playing, setPlaying] = useState(false);
  const transition = (next: TransportState): void => {
    if (hostRef.current?.contains(document.activeElement)) restoreFocus.current = true;
    setState(next);
  };
  useLayoutEffect(() => {
    if (!restoreFocus.current) return;
    restoreFocus.current = false;
    const host = hostRef.current;
    (host?.querySelector<HTMLButtonElement>("button:not(:disabled)") ?? host)?.focus();
  }, [state.kind]);
  const failPlayback = (detail: string): void => {
    const current = mediaRef.current;
    if (current) {
      current.pause();
      current.removeAttribute("src");
      current.load();
    }
    const url = objectUrlRef.current;
    objectUrlRef.current = null;
    if (url) URL.revokeObjectURL(url);
    transition({ kind: "failed", detail });
  };

  useEffect(() => {
    setPositionMs(props?.positionMs ?? 0);
    setDurationMs(props?.durationMs ?? null);
    setSelection(props?.selectionStartMs != null && props.selectionEndMs != null ? [props.selectionStartMs, props.selectionEndMs] : null);
  }, [props, owner?.controllerId, owner?.instanceId, owner?.windowId]);

  useEffect(() => {
    let active = true;
    const run: MediaTransportRun = { cancelRequested: false };
    runRef.current = run;
    const previousUrl = objectUrlRef.current;
    objectUrlRef.current = null;
    const media = mediaRef.current;
    if (media) {
      media.pause();
      media.removeAttribute("src");
      media.load();
    }
    if (previousUrl) URL.revokeObjectURL(previousUrl);
    setPlaying(false);
    if (!props) {
      setState({ kind: "failed", detail: invalidContractLabel(value) });
      return () => { active = false; };
    }
    if (props.capability.status === "unsupported") {
      setState({ kind: "unsupported", detail: props.capability.reason ?? props.labels.unsupported });
      return () => { active = false; };
    }
    const resource = props.resource;
    if (!owner || !resource) {
      setState(props.capability.status === "loading" ? { kind: "loading", detail: props.capability.reason ?? props.labels.loading } : { kind: "unsupported", detail: props.labels.unsupported });
      return () => { active = false; };
    }
    if (resource.controllerId !== owner.controllerId || resource.appInstanceId !== owner.instanceId) {
      setState({ kind: "failed", detail: `${MEDIA_TRANSPORT_EXTENSION_ID} · owner-mismatch` });
      return () => { active = false; };
    }
    const revision = BigInt(props.revision);
    const generation = BigInt(resource.generation);
    const parentDocumentId = resource.parentDocumentId;
    setState({ kind: "loading", detail: props.labels.loading });
    const reportProgress = (detail: string, percent?: number) => {
      if (!active || run.cancelRequested) return;
      setState((previous) => previous.kind === "loading" && previous.percent === percent && previous.detail === detail
        ? previous : { kind: "loading", percent, detail });
    };
    void (async () => {
      try {
        const bytes = await collectMediaTransportBytes({
          instanceId: owner.instanceId,
          parentDocumentId,
          revision,
          generation,
          variant: resource.variant,
          ...(resource.windowConfigGeneration === undefined ? {} : { windowId: owner.windowId, windowConfigGeneration: BigInt(resource.windowConfigGeneration) }),
          mediaType: props.mediaType,
          port: owner.port,
          cancelled: () => run.cancelRequested || !active,
          progress: (status) => reportProgress(status.detail || props.labels.loading),
          deliveryProgress: (completed, total) => reportProgress(props.labels.loading, total > 0 ? Math.floor(completed / total * 100) : undefined),
        });
        if (!bytes || run.cancelRequested || !active) {
          if (active) transition({ kind: "cancelled" });
          return;
        }
        const url = URL.createObjectURL(new Blob(bytes.chunks.map((chunk) => chunk.slice().buffer as ArrayBuffer), { type: bytes.mediaType }));
        if (!active) {
          URL.revokeObjectURL(url);
          return;
        }
        objectUrlRef.current = url;
        transition({ kind: "ready", url, mimeType: bytes.mediaType });
      } catch (error) {
        if (active) transition(run.cancelRequested ? { kind: "cancelled" } : {
          kind: "failed",
          detail: owner.faultNotice?.(error, props.locale) ?? mediaPlaybackLabelsV1(props.locale).failed,
        });
      }
    })();
    return () => {
      active = false;
      run.cancelRequested = true;
      if (runRef.current === run) runRef.current = null;
      const url = objectUrlRef.current;
      objectUrlRef.current = null;
      const current = mediaRef.current;
      if (current) {
        current.pause();
        current.removeAttribute("src");
        current.load();
      }
      if (url) URL.revokeObjectURL(url);
    };
  }, [owner?.controllerId, owner?.instanceId, owner?.port, owner?.windowId, props, attempt]);

  const identity = { "data-media-window": owner?.windowId, "data-ui-node-id": nodeId, "data-ui-node-key": nodeKey, lang: props?.locale };
  if (!props) return <div {...identity} data-media-state="invalid"><HostActivity error message={invalidContractLabel(value)} /></div>;
  if (state.kind !== "ready") {
    const loading = state.kind === "loading";
    const message = state.kind === "cancelled" ? props.labels.cancelled : state.kind === "cancelling" ? mediaPlaybackLabelsV1(props.locale).cancelling : state.detail || (loading ? props.labels.loading : props.labels.unsupported);
    const retryable = !!owner && !!props.resource && props.capability.status === "ready" && props.resource.controllerId === owner.controllerId && props.resource.appInstanceId === owner.instanceId;
    const cancel = () => {
      if (runRef.current) runRef.current.cancelRequested = true;
      transition({ kind: "cancelling" });
    };
    return (
      <div {...identity} ref={hostRef} tabIndex={-1} data-media-state={state.kind} className="flex min-h-0 max-h-full min-w-0 flex-col">
        <HostActivity
          message={loading && state.percent !== undefined ? `${message} · ${new Intl.NumberFormat(props.locale, { style: "percent", maximumFractionDigits: 0 }).format(state.percent / 100)}` : message}
          error={state.kind === "failed"}
          progress={loading ? { label: props.labels.progress, value: state.percent, max: 100 } : undefined}
          action={loading && retryable ? { label: props.labels.cancel, run: cancel } : retryable && (state.kind === "cancelled" || state.kind === "failed") ? { label: mediaPlaybackLabelsV1(props.locale).retry, run: () => { transition({ kind: "loading", detail: props.labels.loading }); setAttempt((value) => value + 1); } } : undefined}
        />
      </div>
    );
  }
  const knownDuration = durationMs ?? props.durationMs;
  const maximum = Math.max(1, knownDuration ?? 1);
  const currentSelection = selection ?? [0, maximum];
  const cutValue = props.trim ? trimValueForSelection(props.trim, currentSelection[0], currentSelection[1]) : null;
  const mediaProps = {
    src: state.url,
    preload: "metadata" as const,
    "aria-label": props.kind === "audio" ? props.labels.audio : props.labels.video,
    onPlay: () => setPlaying(true),
    onPause: () => setPlaying(false),
    onEnded: () => setPlaying(false),
    onTimeUpdate: () => setPositionMs(Math.round((mediaRef.current?.currentTime ?? 0) * 1000)),
    onLoadedMetadata: () => { if (mediaRef.current) mediaRef.current.currentTime = props.positionMs / 1000; },
    onDurationChange: () => { const duration = mediaRef.current?.duration; if (duration != null && Number.isFinite(duration)) setDurationMs(Math.max(1, Math.round(duration * 1000))); },
    onError: () => failPlayback(props.labels.unsupported),
  };
  const togglePlayback = () => {
    const media = mediaRef.current;
    const run = runRef.current;
    if (!media || !run) return;
    if (!media.paused) return media.pause();
    void media.play().catch((error: unknown) => {
      if (runRef.current !== run || mediaRef.current !== media || run.cancelRequested) return;
      if (!(error instanceof DOMException && error.name === "AbortError")) failPlayback(props.labels.unsupported);
    });
  };
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>): void => {
    if (event.defaultPrevented || event.nativeEvent.isComposing) return;
    const media = mediaRef.current;
    const target = event.target as { readonly tagName?: string; readonly type?: string };
    const command = media ? mediaKeyCommand({ key: event.key, shiftKey: event.shiftKey, ctrlKey: event.ctrlKey, altKey: event.altKey, metaKey: event.metaKey, targetTag: target.tagName ?? "", targetType: target.type ?? null }, knownDuration) : null;
    if (!media || !command) return;
    event.preventDefault();
    event.stopPropagation();
    if (command.kind === "toggle") return togglePlayback();
    const next = seekedMediaPosition(command, Math.round(media.currentTime * 1000), knownDuration);
    media.currentTime = next / 1000;
    setPositionMs(next);
  };
  return (
    <div {...identity} ref={hostRef} data-media-state="ready" className="flex min-h-0 min-w-0 flex-col overflow-y-auto overscroll-contain [overflow-wrap:anywhere]" style={{ height: props.hostContentHeight }} tabIndex={0} aria-keyshortcuts="Space ArrowLeft ArrowRight Home End" onKeyDown={onKeyDown}>
      {props.kind === "audio" ? <audio ref={(element) => { mediaRef.current = element; }} {...mediaProps} /> : <video ref={(element) => { mediaRef.current = element; }} {...mediaProps} className="min-h-24 w-full flex-1" />}
      <SharedBorderRow orientation="vertical" className="shrink-0" data-media-controls="">
        <SharedBorderRow wrap framed={false} data-shared-border-cell="">
          <button type="button" data-shared-border-cell="" className="min-h-6 max-w-full px-single py-1 hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 pointer-coarse:min-h-[44px]" onClick={togglePlayback}>{playing ? props.labels.pause : props.labels.play}</button>
          <label data-shared-border-cell="" className="flex min-w-0 max-w-full items-center px-single"><span className="sr-only">{props.labels.seek}</span><input className="block min-h-6 min-w-0 w-full accent-accent pointer-coarse:min-h-[44px]" type="range" min={0} max={maximum} value={Math.min(maximum, positionMs)} aria-label={props.labels.seek} aria-valuetext={mediaTimeValueText(positionMs, props.locale, props.labels)} onChange={(event) => { const next = Number(event.currentTarget.value); setPositionMs(next); if (mediaRef.current) mediaRef.current.currentTime = next / 1000; }} /></label>
          <div data-shared-border-cell="" className="flex max-w-full flex-wrap items-center justify-center px-single text-sm tabular-nums">
            <output aria-label={props.labels.position} aria-valuetext={mediaTimeValueText(positionMs, props.locale, props.labels)}>{formatMediaTime(positionMs, props.locale)}</output>
            <span aria-hidden="true">/</span>
            <span className="text-muted-foreground" aria-label={props.labels.duration} aria-valuetext={knownDuration === null ? undefined : mediaTimeValueText(knownDuration, props.locale, props.labels)}>{knownDuration === null ? props.labels.unknownDuration : formatMediaTime(knownDuration, props.locale)}</span>
          </div>
        </SharedBorderRow>
        {knownDuration !== null ? <SharedBorderRow wrap framed={false} data-shared-border-cell="" data-media-selection="">
          <label data-shared-border-cell="" className="min-w-0 max-w-full px-single py-1 text-sm">{props.labels.selectionStart}<input className="block min-h-6 min-w-0 w-full accent-accent pointer-coarse:min-h-[44px]" type="range" min={0} max={Math.max(0, currentSelection[1] - 1)} value={currentSelection[0]} aria-label={props.labels.selectionStart} aria-valuetext={mediaTimeValueText(currentSelection[0], props.locale, props.labels)} onChange={(event) => setSelection([Number(event.currentTarget.value), currentSelection[1]])} /></label>
          <label data-shared-border-cell="" className="min-w-0 max-w-full px-single py-1 text-sm">{props.labels.selectionEnd}<input className="block min-h-6 min-w-0 w-full accent-accent pointer-coarse:min-h-[44px]" type="range" min={Math.min(maximum, currentSelection[0] + 1)} max={maximum} value={currentSelection[1]} aria-label={props.labels.selectionEnd} aria-valuetext={mediaTimeValueText(currentSelection[1], props.locale, props.labels)} onChange={(event) => setSelection([currentSelection[0], Number(event.currentTarget.value)])} /></label>
        </SharedBorderRow> : null}
        {props.keepArtifact && props.resource && owner?.canKeepArtifact && owner.apply ? <button data-shared-border-cell="" className="min-h-6 px-single py-1 hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 pointer-coarse:min-h-[44px]" type="button" onClick={() => { const resource = props.resource!; owner.apply?.("keepPlaybackArtifact", { windowId: owner.windowId, parentDocumentId: resource.parentDocumentId, revision: resource.revision, generation: resource.generation, variant: resource.variant, ...(resource.windowConfigGeneration === undefined ? {} : { windowConfigGeneration: resource.windowConfigGeneration }) }); }}>{props.keepArtifact}</button> : null}
        {props.trim && owner?.apply && knownDuration !== null ? <button data-shared-border-cell="" className="min-h-6 px-single py-1 hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 pointer-coarse:min-h-[44px]" type="button" aria-label={props.labels.cutSelection} disabled={cutValue === null} onClick={() => { if (cutValue !== null) owner.apply?.(props.trim!.actionId, { revision: props.trim!.revision, value: cutValue }); }}>{props.labels.cutSelection}</button> : null}
      </SharedBorderRow>
    </div>
  );
}
