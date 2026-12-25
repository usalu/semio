/** 🎨️ The host of `ui.theme-scope`: themes the form it sits in and shows the form's cover picture and logo, which travel inline as data URLs. */
import { useLayoutEffect, useMemo, useRef, type ReactElement } from "../⚛️react-port/🟦️.ts";
import type { ExtensionHostPropsV1 } from "../🗣️Interpreter/🧩️host-contract/🟦️.ts";
import { applyThemeScope, themePictures } from "./🌈️scope/🟦️.ts";

export function ThemeScopeHost({ value, nodeId, nodeKey }: ExtensionHostPropsV1): ReactElement {
  const element = useRef<HTMLDivElement>(null);
  const { theme, cover, logo } = useMemo(() => themePictures(value), [value]);
  useLayoutEffect(() => {
    const scope = element.current?.closest<HTMLElement>('[role="form"]');
    return scope ? applyThemeScope(scope, theme) : undefined;
  }, [theme.accent, theme.scheme, theme.font, theme.corners]);
  return (
    <div ref={element} data-ui-node-id={nodeId} data-ui-node-key={nodeKey} data-slot="theme-scope" className="flex min-w-0 flex-col items-start gap-single">
      {cover ? <img src={cover.src} alt={cover.alt} className="max-h-48 w-full object-cover" /> : null}
      {logo ? <img src={logo.src} alt={logo.alt} className="max-h-16 max-w-full object-contain" /> : null}
    </div>
  );
}
