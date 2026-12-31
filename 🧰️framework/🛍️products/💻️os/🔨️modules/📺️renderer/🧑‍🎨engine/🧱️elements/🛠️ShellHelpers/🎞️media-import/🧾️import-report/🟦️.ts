import { localizedLabelTextV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
/** 🧾️ One import, told once: where it stands while it runs, and one message naming everything that was refused. */

/** 📶️ `3/24 · IMG_01.jpg`: the picked file being imported, among how many. */
export function importStandingV1(index: number, total: number, name: string): string {
  return total > 1 ? `${index + 1}/${total} · ${name}` : name;
}

const REDUCED_V1 = {
  en: (count: number, edge: number) => (count === 1 ? `1 photo was reduced to at most ${edge} px.` : `${count} photos were reduced to at most ${edge} px.`),
  de: (count: number, edge: number) => (count === 1 ? `1 Foto wurde auf höchstens ${edge} px verkleinert.` : `${count} Fotos wurden auf höchstens ${edge} px verkleinert.`),
} as const;

/** 📝️ Every distinct refusal in the order it came, then how many photos were made smaller; `null` when there is nothing to tell. */
export function importReportV1(refusals: readonly string[], reduced: number, edge: number, locale: string): { readonly text: string; readonly kind: "warning" | "info" } | null {
  const lines = [...new Set(refusals.filter(Boolean))];
  if (reduced > 0) lines.push(localizedLabelTextV1({ en: REDUCED_V1.en(reduced, edge), de: REDUCED_V1.de(reduced, edge) }, locale));
  return lines.length === 0 ? null : { text: lines.join("\n"), kind: refusals.some(Boolean) ? "warning" : "info" };
}

/** 🪣️ Holds back the program's uncoded warnings shown through `ref` until `release`, which restores the shown function and
 * answers what it held. */
export function heldWarningsV1<Show extends (message: string, ...rest: never[]) => void>(ref: { current: Show }): { readonly release: () => readonly string[] } {
  const shown = ref.current;
  const held: string[] = [];
  const hold = ((message: string, ...rest: never[]) => {
    const [kind, code] = rest as unknown as [string | undefined, string | undefined];
    if (kind === "warning" && code === undefined) held.push(message);
    else shown(message, ...rest);
  }) as unknown as Show;
  ref.current = hold;
  return {
    release: () => {
      if (ref.current === hold) ref.current = shown;
      return held;
    },
  };
}
