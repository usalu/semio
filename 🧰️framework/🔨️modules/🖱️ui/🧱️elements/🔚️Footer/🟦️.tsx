// #region 🧲️Header
// 💻️ framework/ui/elements/🔚️Footer/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// 2026 Kinan Sarakbi <kinan.sarak@gmail.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useSharedBorderFrameRef } from "../🗂️WindowChrome/shared-border.ts";
import * as React from "react";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { NavbarBandBody, type NavbarItem } from "../🔝️Navbar/🟦️.tsx";
import { glassClass } from "../../🔨️modules/🌈️surface-presentation/🟦️.ts";
import { SurfaceScope, getLevelZClass } from "../🌈️Surface/🟦️.tsx";
// #endregion 🔌️Adapters

// #region 🎮️Footer
// Bottom navigation bar, symmetric to Navbar — a glass band one layer above the canvas, border on top.
// Consumers MUST provide NavbarItem entries.

/**
 * 🔝️ Props interface for the Footer component.
 **/
export interface FooterProps {
  items: NavbarItem[];
  className?: string;
}

/** 🪟️ Footer mirrors {@link Navbar} exactly (a glass band one layer above the canvas, whose host lets the content run beneath it; centered-item overlay, BASE stacking level — see `Navbar`'s own note for why chrome must never paint above `z-panel`) but anchored to the bottom edge with the border on top instead of the bottom. Memoized: it renders again only for new `items` or `className`. */
const Footer: React.FC<FooterProps> = React.memo(function Footer({ items, className = "" }: FooterProps) {
  const borderRef = useSharedBorderFrameRef<HTMLElement>();
  const normalItems = items.filter((item) => !item.centered);
  const centeredItems = items.filter((item) => item.centered);
  const body = <NavbarBandBody normalItems={normalItems} centeredItems={centeredItems} />;
  return (
    <footer ref={borderRef} id="ui.footer" data-slot="footer" data-shared-border-frame="" data-shared-border-edges="top" data-shared-border-hover="" data-level="panel" data-glass-chip="" data-ui-reveal-region="footer" data-elevation-root="" className={cn("relative h-[var(--footer-band-height)]", getLevelZClass("base"), glassClass, className)}>
      <SurfaceScope level="panel" fill="glass">{body}</SurfaceScope>
    </footer>
  );
});

export { Footer };

// #endregion 🎮️Footer
