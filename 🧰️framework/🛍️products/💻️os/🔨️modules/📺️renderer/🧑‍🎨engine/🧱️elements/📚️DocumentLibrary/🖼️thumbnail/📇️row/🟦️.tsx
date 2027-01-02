import * as React from "../../../⚛️react-port/🟦️.ts";
import type { BrowserLibraryV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { THUMBNAIL_POLICY_V1 } from "../🟦️.ts";

function thumbnailType(bytes: Uint8Array): string {
  return bytes[0] === 0x89 ? "image/png" : bytes[0] === 0xff ? "image/jpeg" : bytes[0] === 0x52 ? "image/webp" : "image/svg+xml";
}

export function thumbnailVisibilityV1() {
  const listeners = new Map<Element, (visible: boolean) => void>();
  let observer: IntersectionObserver | null = null;
  return (element: Element, notify: (visible: boolean) => void) => {
    if (typeof IntersectionObserver === "undefined") { notify(true); return () => {}; }
    observer ??= new IntersectionObserver(entries => {
      for (const entry of entries) listeners.get(entry.target)?.(entry.isIntersecting);
    });
    listeners.set(element, notify);
    observer.observe(element);
    return () => {
      listeners.delete(element);
      observer?.unobserve(element);
      if (listeners.size === 0) { observer?.disconnect(); observer = null; }
    };
  };
}

export function DocumentThumbnailRowV1({ library, id, observe }: Readonly<{ library: BrowserLibraryV1; id: string; observe: ReturnType<typeof thumbnailVisibilityV1> }>): React.ReactElement {
  const [address, setAddress] = React.useState<string | null>(null);
  const [visibility, setVisibility] = React.useState({ visible: false, revision: 0 });
  const visibilityNow = React.useRef(visibility);
  const readBudget = React.useRef<{active: number; resume?: () => void}>({active: 0});
  const element = React.useRef<HTMLSpanElement | null>(null);
  React.useEffect(() => element.current === null ? undefined : observe(element.current, visible => {
    if (visibilityNow.current.visible === visible) return;
    visibilityNow.current = { visible, revision: visibilityNow.current.revision + 1 };
    setVisibility(visibilityNow.current);
  }), [observe]);
  React.useEffect(() => {
    if (!visibility.visible) { setAddress(null); return; }
    const budget = readBudget.current;
    let revision = 0, issued = 0, attempts = 0, live = true, owned: string | null = null, displayed: number | null = null, displayedBytes: Uint8Array | null = null;
    let retry: ReturnType<typeof setTimeout> | undefined;
    const read = async () => {
      if (!live || retry !== undefined || budget.active >= THUMBNAIL_POLICY_V1.maximumConcurrentReads || issued === revision || visibilityNow.current.revision !== visibility.revision) return;
      const reading = issued = revision;
      attempts++;
      budget.active++;
      try {
        const picture = await library.thumbnail(id);
        if (!live || reading !== revision || visibilityNow.current.revision !== visibility.revision) return;
        if (picture !== null && owned !== null && displayed === picture.revision && displayedBytes !== null && displayedBytes.length === picture.bytes.length && picture.bytes.length <= THUMBNAIL_POLICY_V1.maximumBytes && displayedBytes.every((byte, index) => byte === picture.bytes[index])) return;
        const next = picture === null ? null : URL.createObjectURL(new Blob([picture.bytes as Uint8Array<ArrayBuffer>], { type: thumbnailType(picture.bytes) }));
        displayed = picture?.revision ?? null;
        displayedBytes = picture !== null && picture.bytes.length <= THUMBNAIL_POLICY_V1.maximumBytes ? picture.bytes : null;
        if (owned !== null) URL.revokeObjectURL(owned);
        owned = next;
        setAddress(next);
      } catch {
        if (live && reading === revision && visibilityNow.current.revision === visibility.revision && attempts < THUMBNAIL_POLICY_V1.readAttempts) {
          retry = setTimeout(() => { retry = undefined; issued = 0; void read(); }, THUMBNAIL_POLICY_V1.readRetryMilliseconds * attempts);
        }
      } finally {
        budget.active--;
        budget.resume?.();
      }
    };
    const resume = () => { void read(); };
    budget.resume = resume;
    const refresh = () => { if (retry !== undefined) clearTimeout(retry); retry = undefined; revision++; attempts = 0; void read(); };
    const stop = library.subscribe(change => {
      if (change.id !== id) return;
      if (change.revision !== null && displayed !== null && change.revision > displayed) {
        if (owned !== null) URL.revokeObjectURL(owned);
        owned = null; displayed = null; displayedBytes = null; setAddress(null);
      }
      refresh();
    });
    setAddress(null);
    refresh();
    return () => {
      live = false;
      if (budget.resume === resume) delete budget.resume;
      if (retry !== undefined) clearTimeout(retry);
      stop();
      if (owned !== null) URL.revokeObjectURL(owned);
    };
  }, [library, id, visibility]);
  return <span ref={element} data-shared-border-cell="" aria-hidden="true" className="flex min-h-12 w-16 max-w-[25%] shrink-0 items-center justify-center bg-muted/40" data-semio-document-thumbnail={address === null ? "none" : "image"}>
    {address === null ? null : <img src={address} alt="" className="max-h-12 max-w-full" />}
  </span>;
}
