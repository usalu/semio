/** 📤️ Finds the authored export action within the selected format row. */
export function exportRowActionV1(row, locale) {
  return row.getByRole("button", { name: locale === "de-DE" ? /^Exportieren: .+$/u : /^Export: .+$/u });
}
