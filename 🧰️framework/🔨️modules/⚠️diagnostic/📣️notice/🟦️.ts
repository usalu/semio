/** 📣️ Notices: an operation gave a result and says what it adjusted. Wire schema `./🧬️schema/🔣️.json`. */

export const NOTICES_KEY = "$notices";

export interface NoticeText { readonly en: string; readonly de: string }
export interface Notice { readonly code: string; readonly params: Readonly<Record<string, string>>; readonly text: NoticeText }
export interface ItemNotice { readonly item: readonly number[]; readonly notice: Notice }

/** ➕️ The output with `notices` after those it already has; the output itself when there are none to add. */
export function withNotices(output: Readonly<Record<string, unknown>>, notices: readonly Notice[]): Readonly<Record<string, unknown>> {
  if (!notices.length) return output;
  const all = [...readNotices(output).map((found) => found.notice), ...notices];
  return { ...output, [NOTICES_KEY]: { $schema: "notices", ...Object.fromEntries(all.entries()) } };
}

/** 📥️ Every notice of an operator output, in item order. */
export function readNotices(output: Readonly<Record<string, unknown>>): ItemNotice[] {
  const collect = (value: unknown, item: readonly number[]): ItemNotice[] => {
    if (typeof value !== "object" || value === null) return [];
    const entries = value as Record<string, unknown>;
    const numbered = Object.keys(entries).filter((key) => /^\d+$/.test(key)).map(Number).sort((left, right) => left - right);
    if (entries["$schema"] === "notices") return numbered.map((index) => ({ item, notice: entries[index] as Notice }));
    return entries["$schema"] === "list" ? numbered.flatMap((index) => collect(entries[index], [...item, index])) : [];
  };
  return collect(output[NOTICES_KEY], []);
}

/** 🔤️ All notices as one line in `locale`, items as `[2]`; `undefined` without notices or words. */
export function noticeLine(notices: readonly ItemNotice[], locale: string): string | undefined {
  if (locale !== "en" && locale !== "de") return undefined;
  const lines = notices.map(({ item, notice }) => `${item.map((index) => `[${index}]`).join("")}${item.length ? " " : ""}${notice.text[locale]}`);
  return lines.length ? lines.join(" · ") : undefined;
}
