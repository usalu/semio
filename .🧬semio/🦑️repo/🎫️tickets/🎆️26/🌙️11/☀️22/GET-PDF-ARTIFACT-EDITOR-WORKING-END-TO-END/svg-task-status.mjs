export function validSvgPageStatus(locale, aria) {
  if (!aria || typeof aria.label !== "string" || !aria.label || aria.busy !== "true" || typeof aria.value !== "string" || typeof aria.progress !== "string" || !/^(?:[1-9]|1[0-9])$/u.test(aria.progress)) return false;
  const completed = Number(aria.progress);
  const label = locale === "en" ? `Rendering page ${completed + 1} of 20` : locale === "de" ? `Seite ${completed + 1} von 20 wird gerendert` : null;
  return label !== null && (aria.value === label || aria.value.startsWith(label + " · ")) && aria.min === "0" && aria.max === "100" && aria.now === String(Math.floor(completed * 100 / 20));
}
