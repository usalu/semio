/** 🧭️ Requires every requested locale and step to have completed with a passing verdict. */
export function completePackedJourney(aborted: boolean, rows: readonly { locale: string; step: number; ok: boolean }[], locales: readonly string[], steps: readonly number[]): boolean {
  return !aborted && rows.every(row => row.ok) && locales.every(locale => steps.every(step => rows.some(row => row.locale === locale && row.step === step && row.ok)));
}
