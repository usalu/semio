/** 🧭️ Which way an encoded edit leaves: one batch, the parts of one atomic group that peers apply only when whole, or not at all.
 * Size alone decides, so no tool name or command has to opt in. */
export const EDIT_BATCH_MAXIMUM_BYTES = 262_144;
export const EDIT_PART_BYTES = 65_536;
export const EDIT_GROUP_MAXIMUM_BYTES = 8 * 1024 * 1024;

export type EditLane = Readonly<{ lane: "batch" }> | Readonly<{ lane: "atomic"; parts: number }> | Readonly<{ lane: "refused"; text: Readonly<{ en: string; de: string }> }>;

export const EDIT_TOO_LARGE_TEXT = { en: "This change is too large to share. Apply it in smaller steps.", de: "Diese Änderung ist zu groß zum Teilen. In kleineren Schritten ausführen." } as const;

/** 🚦️ The lane of an edit of `encodedBytes` bytes. */
export function editLane(encodedBytes: number): EditLane {
  if (!Number.isSafeInteger(encodedBytes) || encodedBytes < 1) throw new Error("edit lane: encoded size");
  if (encodedBytes <= EDIT_BATCH_MAXIMUM_BYTES) return { lane: "batch" };
  if (encodedBytes <= EDIT_GROUP_MAXIMUM_BYTES) return { lane: "atomic", parts: Math.ceil(encodedBytes / EDIT_PART_BYTES) };
  return { lane: "refused", text: EDIT_TOO_LARGE_TEXT };
}
