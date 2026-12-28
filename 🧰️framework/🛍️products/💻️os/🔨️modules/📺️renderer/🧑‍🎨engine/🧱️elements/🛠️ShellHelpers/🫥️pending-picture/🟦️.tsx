import { Button } from "@semio-tech/ui-react";
import { useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

type Target = Readonly<{ shell: object; owner: Readonly<{ plugin: string; app: string; instance: number; window: string }> }>;
type Picture = Readonly<{ name: string; preview: string; progress: number; cancel: () => void }>;
function createShellPictures() {
  const pictures = new Map<string, Picture>();
  const listeners = new Set<() => void>();
  return {
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    read: (key: string) => pictures.get(key) ?? null,
    publish(key: string, picture: Picture | null) {
      if (picture) pictures.set(key, picture);
      else pictures.delete(key);
      for (const listener of listeners) listener();
    },
  };
}

const shells = new WeakMap<object, ReturnType<typeof createShellPictures>>();

function pictureSlot({ shell, owner }: Target) {
  let store = shells.get(shell);
  if (!store) shells.set(shell, store = createShellPictures());
  const key = JSON.stringify([owner.plugin, owner.app, owner.instance, owner.window]);
  return { store, key };
}

/** 🖼️ Reuses the bounded import preview and gives each transfer control of its own notice. */
export function showPendingImportV1(input: Target & Readonly<{ name: string; preview: string; current(): boolean; cancel(): void }>) {
  const { store, key } = pictureSlot(input);
  const publish = (picture: Picture | null) => store.publish(key, picture);
  const drop = () => {
    if (store.read(key)?.cancel === cancel) publish(null);
  };
  const cancel = () => {
    if (store.read(key)?.cancel !== cancel) return;
    drop();
    if (input.current()) input.cancel();
  };
  const sent = (share: number) => {
    const picture = store.read(key);
    if (picture?.cancel !== cancel) return;
    if (!input.current()) return drop();
    const progress = Math.min(100, Math.round(share * 100));
    if (progress > picture.progress) publish({ ...picture, progress });
  };
  if (input.current()) publish({ name: input.name, preview: input.preview, progress: 0, cancel });
  return { sent, drop };
}

/** 🏞️ Displays a transfer in the owning window without taking focus or shifting its canvas. */
export function PendingPictureV1(props: Target & Readonly<{ locale: string }>) {
  const { store, key } = pictureSlot(props);
  const picture = useSyncExternalStore(store.subscribe, () => store.read(key), () => null);
  if (!picture) return null;
  const cancel = localizedLabelTextV1({ en: "Cancel", de: "Abbrechen" }, props.locale);
  return (
    <div data-shared-border-frame="" data-shared-border-cells="" data-shared-border-edges="top" className="absolute inset-x-0 bottom-0 z-30 flex min-w-0 items-stretch ui-surface">
      <img alt="" src={picture.preview} data-shared-border-cell="" className="size-medium shrink-0 object-contain" />
      <div role="progressbar" aria-label={picture.name} aria-valuenow={picture.progress} data-shared-border-cell="" className="relative flex min-w-0 flex-1 items-center px-single">
        <span className="truncate">{picture.name}</span>
        <span className="absolute bottom-0 start-0 h-px bg-accent" style={{ width: picture.progress+"%" }} />
      </div>
      <Button type="button" icon="x" aria-label={cancel} title={cancel} onClick={picture.cancel} />
    </div>
  );
}
