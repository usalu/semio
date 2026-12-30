import { reactHostPort } from "@semio-tech/ui/elements/Ports/react";
import { resolveElementsSurfaceChromeRoot } from "@semio-tech/ui/appearance";
import { shellNavbarTrailingEndWidthByRoot, shellNavbarTrailingEndWidthListenersByRoot } from "@semio-tech/ui/modules/chrome-safe-area";
import { useShellScopeOptional } from "@semio-tech/ui/elements/ShellScope";
import { SharedBorderRow } from "@semio-tech/ui/elements/SharedBorderRow";
import { useLabel } from "@semio-tech/ui/elements/Label";
import { Toggle } from "@semio-tech/ui/elements/Toggle";
import { Minimize2Icon, Maximize2Icon, Icon } from "@semio-tech/ui/elements/Icons";
import * as React from "react";
import { setNavbarTrailingChrome } from "@semio-tech/ui/elements/Navbar";
import { cn } from "@semio-tech/ui/modules/class-name-composition";
import { borderNormalBottomClass } from "@semio-tech/ui/modules/border-presentation";
import { navbarIconLabelsClassName } from "@semio-tech/ui/modules/chrome-class-names";

// #region 🖥️Fullscreen

const DOCUMENT_FULLSCREEN_CHANGE_EVENTS = ["fullscreenchange", "webkitfullscreenchange"] as const;

type FullscreenDocument = Document & {
  webkitFullscreenElement?: Element | null;
  webkitExitFullscreen?: () => Promise<void> | void;
};

type FullscreenHTMLElement = HTMLElement & {
  webkitRequestFullscreen?: () => Promise<void> | void;
};

/** 🖥️ Whether the browser document is in fullscreen mode. */
export function readDocumentFullscreenActive(doc: Document = document): boolean {
  const typed = doc as FullscreenDocument;
  return !!(typed.fullscreenElement ?? typed.webkitFullscreenElement);
}

/** ⏯️ Enter or exit browser fullscreen. `root` is the element requesting fullscreen — a shell's
 * own root (e.g. `ShellScope.rootRef.current`) so going fullscreen from within one embedded shell fills
 * the screen with just that shell's content, not the whole page (other mounted shells included);
 * omitted, defaults to `document.documentElement` (the single-shell-per-page case, unchanged). The
 * Fullscreen API only ever has one fullscreen element at a time regardless of which root requested it. */
export async function toggleDocumentFullscreen(root: Element = document.documentElement): Promise<void> {
  const typedRoot = root as FullscreenHTMLElement;
  const doc = root.ownerDocument;
  const typedDoc = doc as FullscreenDocument;
  if (readDocumentFullscreenActive(doc)) {
    if (typedDoc.exitFullscreen) await typedDoc.exitFullscreen();
    else typedDoc.webkitExitFullscreen?.();
    return;
  }
  if (typedRoot.requestFullscreen) await typedRoot.requestFullscreen();
  else typedRoot.webkitRequestFullscreen?.();
}

/** 👣️ Tracks browser fullscreen state for shell chrome. `root` scopes which element requests
 * fullscreen — see {@link toggleDocumentFullscreen}'s doc. */
export function useDocumentFullscreen(root?: Element): { isFullscreen: boolean; toggle: () => void } {
  const [isFullscreen, setIsFullscreen] = reactHostPort.useState(() => (typeof document !== "undefined" ? readDocumentFullscreenActive() : false));

  reactHostPort.useEffect(() => {
    if (typeof document === "undefined") return;
    const sync = () => setIsFullscreen(readDocumentFullscreenActive());
    sync();
    for (const event of DOCUMENT_FULLSCREEN_CHANGE_EVENTS) {
      document.addEventListener(event, sync);
    }
    return () => {
      for (const event of DOCUMENT_FULLSCREEN_CHANGE_EVENTS) {
        document.removeEventListener(event, sync);
      }
    };
  }, []);

  const toggle = reactHostPort.useCallback(() => {
    void toggleDocumentFullscreen(root).catch((error) => console.error("Fullscreen request was rejected", error));
  }, [root]);

  return { isFullscreen, toggle };
}

export function publishShellNavbarTrailingEndWidthPx(root: HTMLElement | undefined, width: number): void {
  const key = resolveElementsSurfaceChromeRoot(root);
  if (!key || width < 0 || width === shellNavbarTrailingEndWidthByRoot.get(key)) return;
  shellNavbarTrailingEndWidthByRoot.set(key, width);
  for (const listener of shellNavbarTrailingEndWidthListenersByRoot.get(key) ?? []) listener();
}

function NavbarFullscreenToggle({ onToggle }: { readonly onToggle?: () => void }) {
  const shellScope = useShellScopeOptional();
  const { isFullscreen, toggle } = useDocumentFullscreen(shellScope?.rootRef.current ?? undefined);
  const enterLabel = useLabel("ui.fullscreen.toggle");
  const exitLabel = useLabel("ui.fullscreen.exit");
  return (
    <Toggle
      id="ui.fullscreen.toggle"
      text={isFullscreen ? exitLabel : enterLabel}
      pressed={isFullscreen}
      onPressedChange={onToggle ?? toggle}
      icon={isFullscreen ? <Minimize2Icon className="size-small" /> : <Maximize2Icon className="size-small" />}
    />
  );
}

/** 💬️ Navbar trailing chrome (chat toggle, fullscreen, …) — parks width so center labels do not collapse when panels open. */
export function NavbarTrailingChromeSlot({
  beforeFullscreen,
  showFullscreenToggle = true,
  onFullscreenToggle,
}: {
  readonly beforeFullscreen?: React.ReactNode;
  readonly showFullscreenToggle?: boolean;
  readonly onFullscreenToggle?: () => void;
} = {}) {
  const shellScope = useShellScopeOptional();
  const root = shellScope?.rootRef.current ?? undefined;
  const shellRef = reactHostPort.useRef<HTMLDivElement>(null);
  const [parkedMinWidth, setParkedMinWidth] = reactHostPort.useState(0);

  const [resizeRevision, setResizeRevision] = reactHostPort.useState(0);

  reactHostPort.useEffect(() => {
    const release = () => {
      setParkedMinWidth(0);
      setResizeRevision(revision => revision + 1);
    };
    window.addEventListener("resize", release);
    return () => window.removeEventListener("resize", release);
  }, []);

  reactHostPort.useLayoutEffect(() => {
    const shell = shellRef.current;
    if (!shell || typeof ResizeObserver !== "function") return;
    const observer = new ResizeObserver(([entry]) => {
      const width = entry?.borderBoxSize[0]?.inlineSize;
      if (width === undefined) return;
      setParkedMinWidth(width);
      publishShellNavbarTrailingEndWidthPx(root, width);
    });
    observer.observe(shell, { box: "border-box" });
    return () => observer.disconnect();
  }, [root, resizeRevision]);

  return (
    <div ref={shellRef} key="navbarTrailingChrome" data-slot="navbar-trailing-chrome" className={cn("ms-auto flex h-full shrink-0 min-w-fit items-stretch", navbarIconLabelsClassName)} style={parkedMinWidth > 0 ? { minWidth: parkedMinWidth } : undefined}>
      {beforeFullscreen}
      {showFullscreenToggle ? <NavbarFullscreenToggle onToggle={onFullscreenToggle} /> : null}
    </div>
  );
}
setNavbarTrailingChrome(NavbarTrailingChromeSlot);
// #endregion 🧪️NavbarExampleSelect

// Draggable Electron-style window title bar with minimize/maximize/close controls.
// Consumers MUST omit `controls` on non-Electron hosts; no control buttons render without it.

/** 🪟️ Configuration for {@link DesktopTitlebar} window controls. */
export interface DesktopTitlebarProps {
  title: string;
  controls?: { minimize(): void; maximize(): void; close(): void };
  children?: React.ReactNode;
}

/** 🎛️ Draggable title bar row with a title, extra chrome, and window controls. @see https://www.electronjs.org/docs/latest/tutorial/custom-title-bar */
export function DesktopTitlebar({ title, controls, children }: DesktopTitlebarProps): React.ReactElement {
  const minimizeLabel = useLabel("ui.common.minimize");
  const maximizeLabel = useLabel("ui.common.maximize");
  const closeLabel = useLabel("ui.common.close");
  return (
    <div data-slot="desktop-titlebar" className={cn(borderNormalBottomClass, "flex h-large shrink-0 items-center ps-single")} style={{ WebkitAppRegion: "drag" } as React.CSSProperties}>
      <span className="truncate text-sm font-semibold">{title}</span>
      {children}
      {controls ? (
        <SharedBorderRow data-slot="desktop-window-controls" edges={["left"]} className="ms-auto h-full shrink-0" style={{ WebkitAppRegion: "no-drag" } as React.CSSProperties}>
          <button data-shared-border-cell="" type="button" onClick={controls.minimize} aria-label={minimizeLabel} className="min-w-6 cursor-pointer px-single pointer-coarse:min-w-11 text-muted-foreground transition-colors hover:bg-hover-window hover:text-foreground">
            <Icon icon="minus" size="tiny" />
          </button>
          <button data-shared-border-cell="" type="button" onClick={controls.maximize} aria-label={maximizeLabel} className="min-w-6 cursor-pointer px-single pointer-coarse:min-w-11 text-muted-foreground transition-colors hover:bg-hover-window hover:text-foreground">
            <Icon icon="square" size="tiny" />
          </button>
          <button data-shared-border-cell="" type="button" onClick={controls.close} aria-label={closeLabel} className="min-w-6 cursor-pointer px-single pointer-coarse:min-w-11 text-muted-foreground transition-colors hover:bg-destructive-bg hover:text-destructive-foreground">
            <Icon icon="x" size="tiny" />
          </button>
        </SharedBorderRow>
      ) : null}
    </div>
  );
}
