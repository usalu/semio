/** 🥣 Owns the shared context menu chrome frames that menus and ghost surfaces render inside. */
import * as React from "react";
import { reactHostPort } from "../../🔌️Ports/⚛️react/🟦️.ts";
import { cn } from "../../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { Icon, type IconSource } from "../../🔣️Icons/🟦️.tsx";
import { WindowChrome, windowChromeTitleChipClass } from "../../🗂️WindowChrome/🟦️.tsx";

/** 🪟 Keeps portal focus and deferred selections attached to the originating editor surface. */
export const MenuSurfaceContext = reactHostPort.createContext<{ readonly id: string; readonly ref: React.RefObject<HTMLElement | null> } | null>(null);

/** 🪟️ Each menu owns its mounted frame while nested portals retain the originating window identity. */
function useMenuFrame(forwarded: React.ForwardedRef<HTMLDivElement>) {
  const parent = reactHostPort.useContext(MenuSurfaceContext);
  const localId = reactHostPort.useId();
  const id = parent?.id ?? localId;
  const ref = reactHostPort.useRef<HTMLDivElement | null>(null);
  const surface = reactHostPort.useMemo(() => ({ id, ref }), [id]);
  const attach = reactHostPort.useCallback((node: HTMLDivElement | null) => {
    ref.current = node;
    if (typeof forwarded === "function") forwarded(node);
    else if (forwarded) forwarded.current = node;
  }, [forwarded]);
  return { surface, attach };
}

const menuFrameClass = "z-menu w-max min-w-[min(10rem,100dvw)] max-w-[100dvw]";

/** 🪟️ Context menu frame: one rectangle with a glass title chip overlaid on its top row, no enlarge/close; the menu rows scroll beneath the chip. Forwards its ref to the outer window-chrome stack so callers (e.g. {@link ContextMenuController}'s on-screen clamp) can measure/adjust the rendered surface. */
export const ContextMenuChrome = reactHostPort.forwardRef<HTMLDivElement, { readonly title?: string; readonly icon: IconSource; readonly children: React.ReactNode; readonly className?: string; readonly style?: React.CSSProperties }>(
  ({ title, icon, children, className, style }, ref) => {
    const { surface, attach } = useMenuFrame(ref);
    return (
      <WindowChrome
        ref={attach}
        stackDataAttrs={{ "data-window-focus-owner": surface.id }}
        active={true}
        capFitContent={true}
        level="menu"
        stackSlot="context-menu-content"
        className={cn(menuFrameClass, className)}
        style={style}
        titleChips={
          title === undefined ? undefined : (
            <div data-slot="context-menu-title-chip" className={cn(windowChromeTitleChipClass, "flex min-w-0 items-center gap-single")}>
              <Icon icon={icon} size="small" className="shrink-0" />
              <span className="truncate">{title}</span>
            </div>
          )
        }
        body={<MenuSurfaceContext.Provider value={surface}>{children}</MenuSurfaceContext.Provider>}
        bodyClassName="pointer-events-auto px-0"
      />
    );
  },
);

/** 🪜️ Submenu wing: a chipless rectangular frame placed so its edge coincides with its parent frame's edge; the shared border compositor resolves the coincident edge to one line. */
export const ContextMenuWingFrame = reactHostPort.forwardRef<HTMLDivElement, { readonly parentKey: string; readonly children: React.ReactNode; readonly className?: string; readonly style?: React.CSSProperties }>(
  ({ parentKey, children, className, style }, ref) => {
    const { surface, attach } = useMenuFrame(ref);
    return (
      <WindowChrome
        ref={attach}
        active={true}
        level="menu"
        stackSlot="context-menu-submenu"
        stackDataAttrs={{ "data-context-menu-submenu-of": parentKey, "data-window-focus-owner": surface.id }}
        className={cn(menuFrameClass, className)}
        style={style}
        body={<MenuSurfaceContext.Provider value={surface}>{children}</MenuSurfaceContext.Provider>}
        bodyClassName="pointer-events-auto px-0"
      />
    );
  },
);
