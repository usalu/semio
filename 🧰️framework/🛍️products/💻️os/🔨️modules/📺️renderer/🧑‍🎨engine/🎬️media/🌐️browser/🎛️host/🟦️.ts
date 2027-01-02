import { formatMediaTime, mediaKeyCommand, mediaTimeValueText, seekedMediaPosition, trimValueForSelection } from "../../../../../🔌️plugin/🪟️window-kits/🎬️media/🟦️.ts";
import { collectMediaTransportBytes, MediaExportNotice, mediaPlaybackLabelsV1, type MediaTransportPort } from "../../🚚️lifecycle/🟦️.ts";
import { mediaSlotAuthorityKey, selectedBrowserPlaybackArtifactV1, type BrowserMediaKeepProgressV1, type PresentedMediaSlot } from "../🟦️.ts";

type MediaHost = { readonly element: HTMLDivElement; readonly authority: string; place: (slot: PresentedMediaSlot) => void; dispose: () => void };
type ApplyMediaAction = (action: string, args: Readonly<Record<string, unknown>>, progress?: BrowserMediaKeepProgressV1) => void | Promise<void>;
const keptWavText = {
  en: { activate: "Opening the WAV editor…", export: "Rendering WAV…", import: "Importing WAV…", archive: "Verifying the artifact…", catalog: "Updating the local catalog…", published: "WAV saved to the local catalog.", pending: "WAV saved. The local catalog is still updating.", cancelled: "WAV save cancelled.", failed: "Could not save the WAV artifact." },
  de: { activate: "WAV-Editor wird geöffnet …", export: "WAV wird gerendert …", import: "WAV wird importiert …", archive: "Artefakt wird geprüft …", catalog: "Lokaler Katalog wird aktualisiert …", published: "WAV im lokalen Katalog gespeichert.", pending: "WAV gespeichert. Der lokale Katalog wird noch aktualisiert.", cancelled: "Speichern der WAV-Datei abgebrochen.", failed: "Die WAV-Datei konnte nicht gespeichert werden." },
} as const;
function createHost(slot: PresentedMediaSlot, port: MediaTransportPort, apply?: ApplyMediaAction): MediaHost {
  const props = slot.props;
  const playback = mediaPlaybackLabelsV1(props.locale);
  const element = document.createElement("div");
  element.dataset.mediaSlot = slot.token;
  element.dataset.mediaWindow = slot.windowId;
  element.dataset.mediaKind = props.kind;
  element.dataset.mediaType = props.mediaType;
  element.dataset.uiNodeId = slot.nodeId;
  element.dataset.uiNodeKey = slot.nodeKey;
  element.lang = props.locale;
  element.dataset.sharedBorderFrame = "";
  element.style.cssText = "position:absolute;pointer-events:auto;overflow:hidden;display:flex;flex-direction:column;gap:0;padding:0;box-sizing:border-box;background:var(--base,Canvas);color:var(--foreground,CanvasText);";
  const controls = document.createElement("div");
  controls.dataset.sharedBorderGroup = "";
  controls.dataset.sharedBorderCell = "";
  controls.dataset.sharedBorderScroll = "vertical";
  controls.style.cssText = "display:flex;flex-direction:column;min-height:0;overflow:auto;overscroll-behavior:contain;overflow-wrap:anywhere;";
  element.append(controls);
  const cell = <T extends HTMLElement>(node: T): T => {
    node.dataset.sharedBorderCell = "";
    node.style.cssText = "box-sizing:border-box;flex:none;min-width:0;width:100%;margin:0;border:0;";
    return node;
  };
  for (const type of ["pointerdown", "pointerup", "pointermove", "pointercancel", "click", "dblclick", "wheel", "contextmenu", "input", "change"]) element.addEventListener(type, (event) => event.stopPropagation());
  let active = true;
  let cancelled = false;
  let canKeepArtifact = slot.canKeepArtifact === true;
  let keep: HTMLButtonElement | undefined;
  let url: string | null = null;
  let media: HTMLMediaElement | null = null;
  let position = props.positionMs;
  let duration = props.durationMs;
  let selection: [number, number] | null = props.selectionStartMs !== null && props.selectionEndMs !== null ? [props.selectionStartMs, props.selectionEndMs] : null;
  const release = (): void => {
    const player = media;
    media = null;
    element.onkeydown = null;
    if (player) {
      player.pause();
      player.removeAttribute("src");
      player.load();
    }
    if (url) {
      URL.revokeObjectURL(url);
      url = null;
    }
  };
  const status = (state: string, label: string): void => {
    element.dataset.mediaState = state;
    element.setAttribute("role", "status");
    element.setAttribute("aria-live", "polite");
    element.removeAttribute("tabindex");
    element.removeAttribute("aria-keyshortcuts");
    const message = cell(document.createElement("span"));
    message.textContent = label;
    controls.style.maxHeight = "";
    element.replaceChildren(controls);
    controls.replaceChildren(message);
  };
  const retryStatus = (state: "failed" | "cancelled", label: string): void => {
    const focused = element.contains(document.activeElement);
    status(state, label);
    const retry = cell(document.createElement("button"));
    retry.type = "button";
    retry.dataset.retryMedia = "";
    retry.textContent = playback.retry;
    retry.addEventListener("click", () => { if (active && controls.contains(retry)) load(); }, { once: true });
    controls.append(retry);
    if (focused) retry.focus();
  };
  const failed = (label: string = playback.failed): void => {
    release();
    if (active) retryStatus("failed", label);
  };
  const ready = (): void => {
    if (!active || !url) return;
    const focused = element.contains(document.activeElement);
    const player = document.createElement(props.kind);
    media = player;
    player.preload = "metadata";
    player.autoplay = false;
    player.src = url;
    player.setAttribute("aria-label", props.kind === "audio" ? props.labels.audio : props.labels.video);
    if (props.kind === "video") player.style.cssText = "min-height:0;width:100%;flex:1;object-fit:contain;";
    const button = document.createElement("button");
    button.type = "button";
    const seek = document.createElement("input");
    seek.type = "range";
    seek.min = "0";
    seek.setAttribute("aria-label", props.labels.seek);
    const seekLabel = document.createElement("label");
    seekLabel.append(props.labels.seek, seek);
    const positionOutput = document.createElement("output");
    positionOutput.setAttribute("aria-label", props.labels.position);
    const durationOutput = document.createElement("span");
    durationOutput.setAttribute("aria-label", props.labels.duration);
    const start = document.createElement("input");
    start.type = "range";
    start.setAttribute("aria-label", props.labels.selectionStart);
    const end = document.createElement("input");
    end.type = "range";
    end.setAttribute("aria-label", props.labels.selectionEnd);
    const startLabel = document.createElement("label");
    startLabel.append(props.labels.selectionStart, start);
    const endLabel = document.createElement("label");
    endLabel.append(props.labels.selectionEnd, end);
    const selectionControls = document.createElement("div");
    selectionControls.append(startLabel, endLabel);
    const cut = document.createElement("button");
    cut.type = "button";
    cut.textContent = props.labels.cutSelection;
    cut.setAttribute("aria-label", props.labels.cutSelection);
    cut.hidden = !(props.trim && apply);
    cut.addEventListener("click", () => {
      const selected = selection ?? [0, duration ?? 1];
      const value = props.trim ? trimValueForSelection(props.trim, selected[0], selected[1]) : null;
      if (props.trim && apply && value !== null) void Promise.resolve(apply(props.trim.actionId, { revision: props.trim.revision, value })).catch((error: unknown) => console.warn("[wgpu-host] media action refused", error));
    });
    const update = (): void => {
      if (media !== player) return;
      const maximum = Math.max(1, duration ?? 1);
      const selected = selection ?? [0, maximum];
      button.textContent = player.paused ? props.labels.play : props.labels.pause;
      button.setAttribute("aria-label", button.textContent);
      seek.max = String(maximum);
      seek.value = String(Math.min(maximum, position));
      seek.setAttribute("aria-valuetext", mediaTimeValueText(position, props.locale, props.labels));
      seek.disabled = duration === null;
      positionOutput.textContent = formatMediaTime(position, props.locale);
      positionOutput.setAttribute("aria-valuetext", mediaTimeValueText(position, props.locale, props.labels));
      durationOutput.textContent = duration === null ? props.labels.unknownDuration : formatMediaTime(duration, props.locale);
      if (duration === null) durationOutput.removeAttribute("aria-valuetext");
      else durationOutput.setAttribute("aria-valuetext", mediaTimeValueText(duration, props.locale, props.labels));
      selectionControls.hidden = duration === null;
      cut.disabled = !props.trim || duration === null || trimValueForSelection(props.trim, (selection ?? [0, duration])[0], (selection ?? [0, duration])[1]) === null;
      start.min = "0";
      start.max = String(Math.max(0, selected[1] - 1));
      start.value = String(selected[0]);
      start.setAttribute("aria-valuetext", mediaTimeValueText(selected[0], props.locale, props.labels));
      end.min = String(Math.min(maximum, selected[0] + 1));
      end.max = String(maximum);
      end.value = String(selected[1]);
      end.setAttribute("aria-valuetext", mediaTimeValueText(selected[1], props.locale, props.labels));
    };
    const togglePlayback = (): void => {
      if (media !== player) return;
      if (player.paused) void player.play().catch((error: unknown) => {
        if (media === player && !(error instanceof DOMException && error.name === "AbortError")) failed();
      });
      else player.pause();
    };
    button.addEventListener("click", togglePlayback);
    seek.addEventListener("input", () => { position = Number(seek.value); player.currentTime = position / 1000; update(); });
    start.addEventListener("input", () => { selection = [Number(start.value), (selection ?? [0, duration!])[1]]; update(); });
    end.addEventListener("input", () => { selection = [(selection ?? [0, duration!])[0], Number(end.value)]; update(); });
    for (const type of ["play", "pause", "ended"]) player.addEventListener(type, update);
    player.addEventListener("timeupdate", () => {
      if (media !== player) return;
      position = Math.max(0, Math.round(player.currentTime * 1000));
      update();
    });
    player.addEventListener("loadedmetadata", () => { player.currentTime = Math.min(position, duration ?? position) / 1000; }, { once: true });
    player.addEventListener("durationchange", () => {
      if (media === player && Number.isFinite(player.duration) && player.duration > 0) {
        duration = Math.max(1, Math.round(player.duration * 1000));
        if (selection) selection = [Math.min(duration - 1, selection[0]), Math.min(duration, selection[1])];
        update();
      }
    });
    player.addEventListener("error", () => { if (media === player) failed(props.labels.unsupported); });
    element.tabIndex = 0;
    controls.style.maxHeight = props.kind === "video" ? "50%" : "";
    controls.scrollTop = 0;
    element.setAttribute("aria-keyshortcuts", "Space ArrowLeft ArrowRight Home End");
    element.onkeydown = (event) => {
      const target = event.target as HTMLElement;
      const command = mediaKeyCommand({ key: event.key, shiftKey: event.shiftKey, ctrlKey: event.ctrlKey, altKey: event.altKey, metaKey: event.metaKey, targetTag: target.tagName, targetType: target instanceof HTMLInputElement ? target.type : null }, duration);
      if (!command) {
        if (target instanceof HTMLInputElement && target.type === "range" && ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End", "PageUp", "PageDown"].includes(event.key)) event.stopPropagation();
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      if (command.kind === "toggle") {
        togglePlayback();
        return;
      }
      position = seekedMediaPosition(command, Math.round(player.currentTime * 1000), duration);
      player.currentTime = position / 1000;
      update();
    };
    element.dataset.mediaState = "ready";
    element.removeAttribute("role");
    element.removeAttribute("aria-live");
    for (const range of [seek, start, end]) range.style.cssText = "display:block;width:100%;min-width:0;margin:0;";
    for (const label of [startLabel, endLabel]) label.style.display = "block";
    controls.replaceChildren(cell(button), cell(seekLabel), cell(positionOutput), cell(durationOutput), cell(selectionControls), cell(cut));
    const selected = selectedBrowserPlaybackArtifactV1(slot);
    if (props.keepArtifact && selected && apply) {
      const button = cell(document.createElement("button"));
      button.type = "button";
      button.textContent = props.keepArtifact;
      button.hidden = !canKeepArtifact;
      button.dataset.keepPlaybackArtifact = "";
      const report = cell(document.createElement("span"));
      report.setAttribute("role", "status");
      report.hidden = true;
      const text = keptWavText[props.locale];
      const progress = cell(document.createElement("progress"));
      progress.setAttribute("aria-label", props.labels.progress);
      progress.hidden = true;
      const stop = cell(document.createElement("button"));
      stop.type = "button";
      stop.textContent = props.labels.cancel;
      stop.hidden = true;
      stop.addEventListener("click", async () => {
        if (!active || stop.disabled) return;
        stop.disabled = true;
        try { await apply("cancelKeepPlaybackArtifact", selected); }
        catch { if (active && button.disabled) stop.disabled = false; }
      });
      button.addEventListener("click", async () => {
        if (!active || !canKeepArtifact || button.disabled) return;
        button.disabled = true;
        report.hidden = false;
        report.textContent = text.export;
        progress.hidden = false;
        progress.removeAttribute("value");
        stop.hidden = false;
        stop.disabled = false;
        try {
          await apply("keepPlaybackArtifact", selected, (stage, completed, total) => {
            if (!active) return;
            if (report.textContent !== text[stage]) report.textContent = text[stage];
            if (total && completed !== undefined) {
              progress.max = total;
              progress.value = Math.min(completed, total);
            } else progress.removeAttribute("value");
            if (stage === "catalog") stop.disabled = true;
          });
          if (active) report.textContent = text.published;
        } catch (error) {
          if (active) {
            const code = error instanceof Error ? error.message : "";
            report.textContent = error instanceof MediaExportNotice && error.notice ? error.notice
              : code === "browser-media.keep-publication-pending" ? text.pending : code === "browser-media.keep-cancelled" ? text.cancelled : text.failed;
          }
        } finally {
          if (active) {
            button.disabled = false;
            progress.hidden = true;
            stop.hidden = true;
          }
        }
      });
      keep = button;
      controls.append(button, stop, progress, report);
    }
    element.replaceChildren(player, controls);
    update();
    if (focused) button.focus();
  };
  function load(): void {
    const resource = props.resource;
    if (!resource) return;
    const focused = element.contains(document.activeElement);
    cancelled = false;
    status("loading", props.labels.loading);
    const detail = controls.firstElementChild as HTMLElement;
    const progress = document.createElement("progress");
    progress.setAttribute("aria-label", props.labels.progress);
    let lastPercent = -1;
    const cancel = document.createElement("button");
    cancel.type = "button";
    cancel.textContent = props.labels.cancel;
    cancel.addEventListener("click", () => {
      cancelled = true;
      cancel.disabled = true;
      detail.textContent = playback.cancelling;
    });
    controls.append(cell(progress), cell(cancel));
    if (focused) cancel.focus();
    void collectMediaTransportBytes({ instanceId: slot.appInstanceId, parentDocumentId: slot.parentDocumentId, revision: BigInt(resource.revision), generation: BigInt(resource.generation), variant: resource.variant, ...(resource.windowConfigGeneration === undefined ? {} : { windowId: slot.windowId, windowConfigGeneration: BigInt(resource.windowConfigGeneration) }), mediaType: props.mediaType, port, cancelled: () => cancelled || !active, progress: (value) => {
      if (!active || cancelled) return;
      progress.dataset.appliedProgress = String(value.applied_progress);
      detail.textContent = value.detail || props.labels.loading;
    }, deliveryProgress: (completed, total) => {
      if (!active || cancelled || total <= 0) return;
      const percent = Math.min(100, Math.max(0, Math.floor(completed * 100 / total)));
      if (percent === lastPercent) return;
      lastPercent = percent;
      progress.max = 100;
      progress.value = percent;
      detail.textContent = `${props.labels.loading} ${new Intl.NumberFormat(props.locale, { style: "percent", maximumFractionDigits: 0 }).format(percent / 100)}`;
    } }).then((bytes) => {
      if (!active) return;
      if (cancelled || !bytes) {
        retryStatus("cancelled", props.labels.cancelled);
        return;
      }
      url = URL.createObjectURL(new Blob(bytes.chunks.map((chunk) => chunk.slice().buffer as ArrayBuffer), { type: bytes.mediaType }));
      ready();
    }).catch((error: unknown) => {
      if (!active) return;
      if (cancelled) status("failed", playback.failed);
      else failed(error instanceof MediaExportNotice ? error.notice ?? undefined : undefined);
    });
  }
  if (props.capability.status === "ready" && props.resource) load();
  else status(props.capability.status, props.capability.reason ?? (props.capability.status === "loading" ? props.labels.loading : props.labels.unsupported));
  const place = (next: PresentedMediaSlot): void => {
    const { rect, clip } = next;
    element.style.left = `${rect.x}px`;
    element.style.top = `${rect.y}px`;
    element.style.width = `${rect.width}px`;
    element.style.height = `${rect.height}px`;
    element.style.zIndex = String(next.paintOrder);
    element.style.visibility = next.occluded ? "hidden" : "visible";
    element.style.pointerEvents = next.occluded ? "none" : "auto";
    element.inert = next.occluded;
    canKeepArtifact = next.canKeepArtifact === true;
    if (keep) keep.hidden = !canKeepArtifact;
    if (next.occluded) element.setAttribute("aria-hidden", "true");
    else element.removeAttribute("aria-hidden");
    const top = Math.max(0, clip.y - rect.y);
    const left = Math.max(0, clip.x - rect.x);
    const right = Math.max(0, rect.x + rect.width - clip.x - clip.width);
    const bottom = Math.max(0, rect.y + rect.height - clip.y - clip.height);
    element.style.clipPath = `inset(${top}px ${right}px ${bottom}px ${left}px)`;
  };
  place(slot);
  return { element, authority: mediaSlotAuthorityKey(slot), place, dispose: () => {
    if (!active) return;
    active = false;
    cancelled = true;
    release();
    element.remove();
  } };
}

/** 🎛️ Reconciles real media controls from the GPU-accepted slot list without remounting stable resources. */
export function createBrowserMediaOverlay(root: HTMLElement, portForSlot: (slot: PresentedMediaSlot) => MediaTransportPort, applyForSlot?: (slot: PresentedMediaSlot) => ApplyMediaAction | undefined): { readonly accept: (slots: readonly PresentedMediaSlot[]) => void; readonly owns: (windowId: string, nodeId: number, nodeKey: string) => boolean; readonly dispose: () => void } {
  const overlay = document.createElement("div");
  overlay.dataset.wgpuMediaOverlay = "true";
  overlay.style.cssText = "position:absolute;inset:0;pointer-events:none;overflow:hidden;";
  root.append(overlay);
  const hosts = new Map<string, MediaHost>();
  let slots: readonly PresentedMediaSlot[] = [];
  let disposed = false;
  const dispose = (): void => {
    for (const host of hosts.values()) host.dispose();
    hosts.clear();
    slots = [];
  };
  return {
    accept: (next) => {
      if (disposed) return;
      const tokens = new Set(next.map((slot) => slot.token));
      for (const [token, host] of hosts) if (!tokens.has(token)) { host.dispose(); hosts.delete(token); }
      for (const slot of next) {
        let host = hosts.get(slot.token);
        if (host && host.authority !== mediaSlotAuthorityKey(slot)) { host.dispose(); hosts.delete(slot.token); host = undefined; }
        if (!host) { host = createHost(slot, portForSlot(slot), applyForSlot?.(slot)); hosts.set(slot.token, host); overlay.append(host.element); }
        host.place(slot);
      }
      slots = next;
    },
    owns: (windowId, nodeId, nodeKey) => slots.some((slot) => slot.windowId === windowId && slot.nodeId === String(nodeId) && slot.nodeKey === nodeKey),
    dispose: () => { if (disposed) return; disposed = true; dispose(); overlay.remove(); },
  };
}
