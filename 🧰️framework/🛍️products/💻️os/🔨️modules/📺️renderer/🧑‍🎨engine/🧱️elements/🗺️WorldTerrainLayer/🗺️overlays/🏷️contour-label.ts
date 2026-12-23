/** 🔤️ A contour line's elevation in metres with the decimal mark of `locale`; an unknown locale reads every language. */
export function terrainContourLabelText(elevation: number, locale: string): string {
  const primary = locale.toLowerCase().split(/[-_]/u)[0];
  const languages = primary === "en" || primary === "de" ? [primary] : ["en", "de"];
  const value = Math.round(elevation * 1000) / 1000 + 0;
  return [...new Set(languages.map((language) => `${new Intl.NumberFormat(language, { useGrouping: false, maximumFractionDigits: 3 }).format(value)} m`))].join(" / ");
}
