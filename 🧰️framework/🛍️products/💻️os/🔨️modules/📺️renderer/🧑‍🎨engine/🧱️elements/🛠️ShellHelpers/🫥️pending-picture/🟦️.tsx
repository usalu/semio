import { createPendingPicturesV1, decodePendingPictureV1, type PendingPictureV1 as Picture } from "./🟦️.ts";
import { createContext, useCallback, useLayoutEffect, useSyncExternalStore, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import { fittedPictureSizeV1 } from "../📐️picture-limit/🟦️.ts";
import { Button, Progress, SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

export type Target = Readonly<{ shell: object; owner: Readonly<{ plugin: string; app: string; instance: number; window: string }>; document?: string; progressInWindow?: boolean }>;
export const PendingPictureTargetContext = createContext<Target | null>(null);
const shells = new WeakMap<object, ReturnType<typeof createPendingPicturesV1>>();

function pictureSlot({ shell, owner, document }: Target) {
  let store = shells.get(shell);
  if (!store) shells.set(shell, store = createPendingPicturesV1());
  return { store, key: JSON.stringify([owner.plugin, owner.app, owner.instance, owner.window, document ?? null]) };
}

/** 🖼️ Each transfer owns its bitmap and retires it only on settlement or cancellation. */
export function showPendingImportV1(input: Target & Readonly<{ name: string; preview?: string; file?: File; maximumPixels?: number; current(): boolean; cancel(): void }>) {
  const { store, key } = pictureSlot(input);
  const handle = store.begin({ owner: key, name: input.name, preview: input.preview || undefined, current: input.current, cancel: input.cancel, width: 0, height: 0, image: null });
  if (!input.current()) handle.drop();
  else if (input.file) void decodePendingPictureV1(input.file, handle.current).then(decoded => {
    if (!decoded) return;
    const size = fittedPictureSizeV1(decoded.width, decoded.height, input.maximumPixels ?? decoded.width * decoded.height);
    handle.attach(decoded.image, size.width, size.height);
  }).catch(() => {});
  return { sent: handle.sent, drop: handle.drop };
}

const empty = () => 0;

export function usePendingPicturesV1(target: Target | null, documentId?: string): readonly Picture[] {
  const { store, key } = target ? pictureSlot(target) : { store: null, key: "" };
  const subscribe = useCallback((listener: () => void) => store?.subscribe(key, listener) ?? (() => {}), [store, key]);
  useSyncExternalStore(subscribe, () => store?.version(key) ?? 0, empty);
  useLayoutEffect(() => documentId === undefined ? undefined : store?.see(key, documentId), [store, key, documentId]);
  if (!store) return [];
  return documentId === undefined ? store.visible(key) : store.shown(key, documentId);
}

export function ImportProgressV1({ pictures, locale }: { pictures: readonly Picture[]; locale: string }) {
  if (!pictures.length) return null;
  const cancel = localizedLabelTextV1({ en: "Cancel import", de: "Import abbrechen" }, locale);
  return (
    <SharedBorderRow data-paint2d-pending-import="" data-surface-control="" orientation="vertical" edges={["top"]} scrollable={{ frameClassName: "absolute inset-x-0 bottom-0 z-50 max-h-[50%] bg-background" }}>
      {pictures.map(picture => {
        const name = `${cancel} · ${picture.name}`;
        return (
          <SharedBorderRow key={picture.id} className="w-full min-w-0 shrink-0">
            {picture.preview && <img alt="" src={picture.preview} data-shared-border-cell="" className="size-medium shrink-0 object-contain" />}
            <SharedBorderRowCell role="status" className="min-w-0 flex-1 text-xs"><span className="truncate" title={picture.name}>{picture.name}</span></SharedBorderRowCell>
            <Progress label={picture.name} value={picture.sent === 1 ? undefined : picture.sent ?? 0} className="min-w-0" />
            <Button type="button" icon="x" className="min-h-6 min-w-6 shrink-0 pointer-coarse:min-h-[44px] pointer-coarse:min-w-[44px]" aria-label={name} title={name} onClick={picture.cancel} />
          </SharedBorderRow>
        );
      })}
    </SharedBorderRow>
  );
}

export function PendingPictureV1(props: Target & Readonly<{ locale: string }>) {
  return <ImportProgressV1 pictures={usePendingPicturesV1(props)} locale={props.locale} />;
}

export function PendingPictureWindowV1({ children, locale, ...target }: Target & { locale: string; children: ReactNode }) {
  return (
    <PendingPictureTargetContext.Provider value={{ ...target, progressInWindow: true }}>
      {children}
      <PendingPictureV1 {...target} locale={locale} />
    </PendingPictureTargetContext.Provider>
  );
}
