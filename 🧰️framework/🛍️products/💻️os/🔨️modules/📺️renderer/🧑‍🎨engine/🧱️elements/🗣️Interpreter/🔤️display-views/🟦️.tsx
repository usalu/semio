/** 🔤️ The display-only retained views: text, button, key-value list, image, progress, extension and unknown component, the busy shell and the activity border.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; importers import this module directly.
 */

import { useCallback, useContext, useEffect, useId, useRef, useState, useSyncExternalStore, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import { useWorldSceneImageSource } from "../../🌐️World3dHost/🎨️mesh-render/🪟️scene-images/🟦️.ts";
import {
  Button,
  cn,
  elementSkeleton,
  loadingBorderElementClass,
  waitingBorderElementClass,
  type ElementSkeletonKind
} from "@semio-tech/ui-react";
import { type Component, type UiNodeRecord } from "@semio-tech/framework";
import { type UiDocumentStore, useUiDocumentRevision } from "../../📃️UiDocumentStore/🟦️.tsx";
import { parseWindowResourcePage, windowResourceMatchesOwner, WindowResourceReader, type WindowResourcePage } from "@semio-tech/ui-contract/window-resource";
import { LocalDocumentOwnerContext, LocalDocumentWindowContext } from "../🧭️local-document-owner/🟦️.ts";
import { useTreeWindowContext } from "../🪟️tree-windows/🟦️.ts";
import { retainedTextBody } from "../🚚️surface-scene-lanes/🟦️.ts";
import { uiAccessibilityValueV1, uiHeadingLevelV1, uiProgressFractionV1 } from "@semio-tech/ui-contract/presentation/accessibility";
import { shellLabel } from "../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { ShellFaultBoundary } from "../../🐚️Shell/🧯️fault-boundary/🟦️.tsx";
import { resolveExtensionHost } from "../🗺️element-host-registry/🟦️.ts";
import { accessibilityAriaProps } from "../📐️layout-accessibility/🟦️.tsx";
import { useHistoryShortcutV1 } from "../../🛠️ShellHelpers/🌳️tree-windows/history-shortcuts";
import { resolveControlIconNode } from "../⚡️action-dispatch/🟦️.tsx";
import { controlDomId } from "../🪪️stable-dom-ids/🟦️.ts";
import { dispatchControlTrigger as dispatchTrigger, hoverPreviewEvents, type UiControlContext } from "../🎛️control-port/🟦️.ts";

//#region 🔖️UiInterpreter
//#region ComponentRenderers
export function activityBorderClass(record: UiNodeRecord): string | undefined {
  if (record.activity === "loading") return loadingBorderElementClass;
  if (record.activity === "waiting") return waitingBorderElementClass;
  return undefined;
}

export function TextView({ record }: { readonly record: UiNodeRecord }) {
  const component = record.component as Extract<Component, { type: "text" }>;
  const id = useId();
  const { props: aria, describedBy } = accessibilityAriaProps(record.accessibility, id);
  const level = uiHeadingLevelV1(component.headingLevel);
  const Element = level === null ? "p" : (`h${level}` as "h1" | "h2" | "h3" | "h4" | "h5" | "h6");
  const focusToken = component.dataAttributes?.focusToken;
  const element = useRef<HTMLParagraphElement>(null);
  useEffect(() => {
    if (focusToken !== undefined) element.current?.focus();
  }, [focusToken]);
  return (
    <Element ref={element} tabIndex={focusToken === undefined ? undefined : -1} className={cn("min-w-0 max-w-full text-foreground [overflow-wrap:anywhere]", component.emphasize || level !== null ? "font-semibold" : "text-sm", component.dataAttributes?.visuallyHidden === "true" && "sr-only")} data-ui-node-id={record.id} data-ui-node-key={record.key} {...aria}>
      {describedBy}
      {component.value}
    </Element>
  );
}

export function ButtonView({ record, context }: { readonly record: UiNodeRecord; readonly context: UiControlContext }) {
  const component = record.component as Extract<Component, { type: "button" }>;
  const id = controlDomId(context, record);
  const shortcut = useHistoryShortcutV1(record);
  const { props: aria, describedBy } = accessibilityAriaProps(record.accessibility, id);
  const [, render] = useState(0);
  const mounted = useRef(true);
  const pending = useRef({ source: context.controls.identity, owner: context.localDocumentOwner, key: record.key, busy: false });
  if (pending.current.source !== context.controls.identity || pending.current.owner !== context.localDocumentOwner || pending.current.key !== record.key) pending.current = { source: context.controls.identity, owner: context.localDocumentOwner, key: record.key, busy: false };
  const state = pending.current;
  useEffect(() => { mounted.current = true; return () => { mounted.current = false; }; }, []);
  const activate = () => {
    const current = context.controls.read(record.id);
    if (state.busy || !current || current.key !== record.key || current.component.type !== "button" || context.controls.disabled(current)) return;
    state.busy = true;
    render((value) => value + 1);
    const finish = () => { if (pending.current !== state || !mounted.current) return; state.busy = false; render((value) => value + 1); };
    try { const completion = dispatchTrigger(context, current, "activate"); if (completion instanceof Promise) void completion.then(finish, finish); else finish(); }
    catch (error) { finish(); throw error; }
  };
  return (
    <>
      <Button
        id={id}
        data-ui-node-id={record.id} data-ui-node-key={record.key}
        data-highlighted={record.style.highlighted || undefined}
        data-tone={record.style.tone ?? undefined}
        text={component.label}
        icon={resolveControlIconNode(component.icon)}
        disabled={context.controls.disabled(record)}
        aria-disabled={state.busy || undefined}
        title={record.accessibility.description ?? undefined}
        aria-label={record.accessibility.label ?? undefined}
        aria-keyshortcuts={shortcut === undefined ? aria["aria-keyshortcuts"] as string | undefined : shortcut ?? undefined}
        aria-labelledby={context.field?.label}
        aria-describedby={[aria["aria-describedby"], context.field?.describedBy].filter(Boolean).join(" ") || undefined}
        aria-invalid={context.field?.invalid || undefined}
        aria-errormessage={context.field?.invalid ? context.field.error : undefined}
        className={cn(state.busy ? loadingBorderElementClass : activityBorderClass(record), record.style.highlighted && "outline outline-2 outline-primary")}
        aria-busy={state.busy || record.activity === "loading" || record.activity === "waiting" || undefined}
        onClick={activate}
        {...hoverPreviewEvents(record, input => dispatchTrigger(context, record, "hoverPreview", input))}
      />
      {describedBy}
    </>
  );
}

export function KeyValueListView({ record }: { readonly record: UiNodeRecord }) {
  const component = record.component as Extract<Component, { type: "keyValueList" }>;
  return (
    <dl className="grid grid-cols-[auto_1fr] gap-x-single gap-y-single text-xs" data-ui-node-id={record.id} data-ui-node-key={record.key}>
      {component.entries.map((entry, index) => (
        <div key={`${entry.label}:${index}`} className="contents">
          <dt className="text-muted-foreground">{entry.label}</dt>
          <dd className="tabular-nums">{entry.value}</dd>
        </div>
      ))}
    </dl>
  );
}

type ImageRecord = UiNodeRecord & { readonly component: Extract<Component, { type: "image" }> };

function SceneImage({ record, source }: { readonly record: ImageRecord; readonly source?: string }) {
  const drawn = useWorldSceneImageSource(source);
  return <img id={`node-${record.id}`} src={drawn || undefined} alt={record.component.alt ?? ""} className="max-h-64 max-w-full object-contain" data-ui-node-id={record.id} data-ui-node-key={record.key} />;
}

function renderImage(record: ImageRecord, source?: string) {
  return <SceneImage record={record} source={source} />;
}

function RetainedImageView({ record, store, bytes }: { readonly record: ImageRecord; readonly store: UiDocumentStore; readonly bytes: number }) {
  const revision = useUiDocumentRevision(store);
  const key = record.component.src;
  const [resolved, setResolved] = useState<{ readonly key: string; readonly bytes: number; readonly text: string }>();
  const current = resolved?.key === key && resolved.bytes === bytes ? resolved.text : undefined;
  useEffect(() => {
    if (current !== undefined) return;
    const text = retainedTextBody(store.getNodeSnapshot, record, key, bytes);
    if (text !== undefined) setResolved({ key, bytes, text });
  }, [store, record, key, bytes, revision, current]);
  return renderImage(record, current);
}

function WindowResourceImageView({ record, store, page, bytes, enabled }: { readonly record: ImageRecord; readonly store: UiDocumentStore; readonly page: WindowResourcePage; readonly bytes: number; readonly enabled: boolean }) {
  const revision = useUiDocumentRevision(store);
  const window = useTreeWindowContext();
  const windowId = useContext(LocalDocumentWindowContext);
  const owned = enabled && windowId !== null && windowResourceMatchesOwner(page.resource, windowId, record.key);
  const request = useRef(owned ? window?.setFormPage : undefined);
  request.current = owned ? window?.setFormPage : undefined;
  const [reader] = useState(() => new WindowResourceReader(page.resource));
  const [state, setState] = useState<{ bytes: number; url?: string; failed?: boolean }>({ bytes: 0 });
  const source = useRef<{ cancel: AbortController; url?: string } | undefined>(undefined);
  const key = page.resource.key;
  useEffect(() => () => {
    request.current?.(key, 0);
    source.current?.cancel.abort();
    if (source.current?.url) URL.revokeObjectURL(source.current.url);
  }, [key]);
  useEffect(() => {
    if (!owned || !request.current) return;
    if (page.index !== reader.next) {
      if (reader.next === 1) request.current(key, 1);
      return;
    }
    const text = retainedTextBody(store.getNodeSnapshot, record, record.component.src, bytes);
    if (text === undefined) return;
    if (!reader.accept(page, text)) {
      setState({ bytes: reader.completedBytes, failed: true });
      request.current?.(key, 0);
      return;
    }
    setState({ bytes: reader.completedBytes });
    if (reader.next !== undefined) {
      request.current?.(key, reader.next);
      return;
    }
    request.current?.(key, 0);
    const value = reader.take();
    if (!value?.startsWith("data:image/")) {
      setState({ bytes: reader.completedBytes, failed: true });
      return;
    }
    const owner = { cancel: new AbortController(), url: undefined as string | undefined };
    source.current = owner;
    void fetch(value, { signal: owner.cancel.signal }).then(response => response.blob()).then(blob => {
      if (owner.cancel.signal.aborted) return;
      owner.url = URL.createObjectURL(blob);
      setState({ bytes: reader.completedBytes, url: owner.url });
    }).catch(() => {
      if (!owner.cancel.signal.aborted) setState({ bytes: reader.completedBytes, failed: true });
    });
  }, [key, owned, page, bytes, reader, record, revision, store, window]);
  if (!owned) return renderImage(record);
  return <div aria-busy={!state.url && !state.failed || undefined}>
    {renderImage(record, state.url)}
    {!state.url && !state.failed && <progress value={state.bytes} max={page.resource.bytes} aria-label={record.component.alt ?? ""} />}
  </div>;
}

const imageOwnerKeys = new WeakMap<object, number>();
let nextImageOwnerKey = 0;

function WindowResourceImageOwner({ record, store, page, bytes }: { readonly record: ImageRecord; readonly store: UiDocumentStore; readonly page: WindowResourcePage; readonly bytes: number }) {
  const owner = useContext(LocalDocumentOwnerContext);
  const windowId = useContext(LocalDocumentWindowContext);
  const subscribe = useCallback((listener: () => void) => owner ? owner.subscribeRetirement(listener) : () => {}, [owner]);
  const active = useSyncExternalStore(subscribe, () => owner?.active !== false, () => owner?.active !== false);
  let ownerKey = owner ? imageOwnerKeys.get(owner) : 0;
  if (owner && ownerKey === undefined) { ownerKey = ++nextImageOwnerKey; imageOwnerKeys.set(owner, ownerKey); }
  return <WindowResourceImageView key={JSON.stringify([page.resource.key, windowId, record.key, ownerKey, active])} record={record} store={store} page={page} bytes={bytes} enabled={active} />;
}

export function ImageView({ record, store }: { readonly record: UiNodeRecord; readonly store: UiDocumentStore }) {
  const image = record as ImageRecord;
  const size = image.component.sourceBodyBytes;
  if (size === undefined) return renderImage(image, image.component.src);
  const page = parseWindowResourcePage(image.component.src);
  return page ? <WindowResourceImageOwner record={image} store={store} page={page} bytes={size} /> : <RetainedImageView record={image} store={store} bytes={size} />;
}

/** 📶️ `Component::Progress` → a real `role="progressbar"`. Determinate bars carry
 * `aria-valuemin`/`max`/`now`/`valuetext` and a fill sized by the shared fraction law; indeterminate bars
 * carry only `aria-busy` and a centred sweep that pulses only when the user has not asked for reduced
 * motion (`motion-safe:`). */
export function ProgressView({ record }: { readonly record: UiNodeRecord }) {
  const component = record.component as Extract<Component, { type: "progress" }>;
  const value = uiAccessibilityValueV1(component);
  const fraction = uiProgressFractionV1(component.completed, component.total);
  const { props: aria, describedBy } = accessibilityAriaProps(record.accessibility, `node-${record.id}`);
  return (
    <div
      role="progressbar"
      data-ui-node-id={record.id}
      data-ui-node-key={record.key}
      aria-valuemin={value.valueMin ?? undefined}
      aria-valuemax={value.valueMax ?? undefined}
      aria-valuenow={value.valueNow ?? undefined}
      aria-valuetext={value.valueText ?? undefined}
      aria-busy={value.busy ? true : undefined}
      {...aria}
      aria-label={record.accessibility.label ?? (value.valueText || undefined)}
      className="bg-muted h-tiny w-full min-w-0 overflow-hidden rounded-full"
    >
      {describedBy}
      <div data-slot="progress-fill" className={fraction === null ? "bg-accent mx-auto h-full w-1/3 motion-safe:animate-pulse" : "bg-accent h-full"} style={fraction === null ? undefined : { width: `${fraction * 100}%` }} />
    </div>
  );
}

export function ExtensionView({ record }: { readonly record: UiNodeRecord }) {
  const component = record.component as Extract<Component, { type: "extension" }>;
  const Host = resolveExtensionHost(component.extension);
  if (Host) return <Host value={component.props} nodeId={record.id} nodeKey={record.key} />;
  return (
    <ShellFaultBoundary boundaryId={`extension-${component.extension}`} fallbackLabel={shellLabel("ui.common.renderError")}>
      <p className="text-muted-foreground text-xs" data-ui-node-id={record.id} data-ui-node-key={record.key}>
        {shellLabel("ui.common.extensionUnavailable")}: {component.extension}
      </p>
    </ShellFaultBoundary>
  );
}

/** 🚧️ An unregistered/unknown `Component::type` — never renders nothing (a silent blank is the
 * failure mode that makes a missing renderer look like a broken document, per the packet brief). */
export function UnknownComponentView({ record }: { readonly record: UiNodeRecord }) {
  const kind = (record.component as { readonly type: string }).type;
  console.error(`Interpreter: unknown component type ${JSON.stringify(kind)} on node ${record.id} ("${record.key}")`);
  return (
    <div role="alert" className="border-destructive text-destructive border border-dashed p-single text-xs" data-ui-node-id={record.id} data-ui-node-key={record.key} data-unknown-component={kind}>
      Unrecognized component: {kind}
    </div>
  );
}
//#endregion ComponentRenderers

export function interpretUiNodeBusyShell(record: UiNodeRecord): ReactNode | null {
  if (record.component.type === "progress" || (record.activity !== "loading" && record.activity !== "waiting")) return null;
  return (
    <div data-ui-node-id={record.id} data-ui-node-key={record.key} data-ui-status={record.activity} className={cn("p-single w-full min-w-0", record.activity === "waiting" ? waitingBorderElementClass : loadingBorderElementClass)} role="status" aria-busy="true">
      {elementSkeleton(record.component.type as ElementSkeletonKind)}
    </div>
  );
}
//#endregion 🔖️UiInterpreter
