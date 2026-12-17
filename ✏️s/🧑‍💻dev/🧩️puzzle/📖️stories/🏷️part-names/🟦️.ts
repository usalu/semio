/** 🏷️ The row name of a story part: its kind name when the fixture carries one, else the `part-2d` text, the id only as the last resort; a kind that is a bare id names nothing without its catalog. */
export type StoryNamedPart = { readonly id: string; readonly partKind?: string; readonly "2d"?: { readonly text?: string } };

const BARE_ID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** 🏷️ See {@link StoryNamedPart}. */
export function storyPartNameV1(part: StoryNamedPart): string {
  if (part.partKind && !BARE_ID.test(part.partKind)) return part.partKind;
  return part["2d"]?.text || part.id;
}
