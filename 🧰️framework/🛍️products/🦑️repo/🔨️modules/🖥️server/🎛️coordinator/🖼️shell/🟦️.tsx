// #region 🧲️Header
// 2025 Ueli Saluz <ueli@semio-tech.com>
// AGPL-3.0
// Root layout for the repo server web app.
// #endregion 🧲️Header

import type { CSSProperties, ReactNode } from "react";
import style from "../../../../../../🔨️modules/🖱️ui/🎨️styling/🔣️.json";
import "./🎨️.css";

export const metadata = {
  title: "semio · repo",
};

const palette = {
  "--repo-light": style.colors.light,
  "--repo-dark": style.colors.dark,
  "--repo-border": style.colors.gray,
  "--repo-active": style.colors.primary,
} as CSSProperties;

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="und">
      <body style={palette}>{children}</body>
    </html>
  );
}
