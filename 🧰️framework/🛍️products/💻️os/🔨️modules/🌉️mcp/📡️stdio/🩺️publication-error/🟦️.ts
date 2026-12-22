export function publicationAdmissionErrorV1(error: unknown): string {
  try { return String(error); } catch { return "unprintable error"; }
}
