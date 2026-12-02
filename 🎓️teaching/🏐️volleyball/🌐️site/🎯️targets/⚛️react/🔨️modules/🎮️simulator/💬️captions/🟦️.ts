/** 💬️ The captions of the stage in the reader's words: the rally module writes a caption as a translation key with arguments (team, role, technique); this turns it into a sentence of the bundle, naming roles and techniques in the reader's language.
 * @see ../../🌐️i18n/🟦️.ts — the translator
 * @see ../../../../../../../🔨️modules/🎬️rally/🎭️choreograph/🟦️.ts — where the captions are written */
import { useEffect, useState } from "react";
import type { Caption } from "../../🔌️library/🎞️timeline/🟦️.ts";
import type { RotationSystem } from "../../🔌️library/🎬️match/🟦️.ts";
import { loadTechniques } from "../../🔌️library/📚️catalogs/🟦️.ts";
import { useSite } from "../../🧭️context/🟦️.tsx";
import type { Translate } from "../../🌐️i18n/🟦️.ts";

let titles: Promise<ReadonlyMap<string, { readonly en: string; readonly de: string }>> | null = null;

/** 🪝️ The name of a technique in the reader's language, from the catalog; until the catalog has loaded the id itself. */
export function useTechniqueName(): (id: string) => string {
  const { language } = useSite();
  const [map, setMap] = useState<ReadonlyMap<string, { readonly en: string; readonly de: string }>>(new Map());
  useEffect(() => {
    let live = true;
    titles ??= loadTechniques().then((list) => new Map(list.map((item) => [item.id, item.title])));
    void titles.then((loaded) => live && setMap(loaded), () => undefined);
    return () => void (live = false);
  }, []);
  return (id) => map.get(id)?.[language] ?? id;
}

/** 💬️ The sentence of a caption. */
export function captionText(caption: Caption, t: Translate, name: (id: string) => string, system: RotationSystem | null): string {
  const args = caption.args ?? {};
  const team = args.team;
  const role = typeof args.role === "string" ? t(`role.${args.role.toUpperCase()}`) : "";
  const rotation = typeof args.rotation === "number" ? system?.rotations.find((entry) => entry.id === args.rotation)?.name ?? String(args.rotation) : "";
  return t(caption.key, {
    team: team === "home" ? t("team.home") : team === "away" ? t("team.away") : "",
    side: team === "home" ? t("side.us") : team === "away" ? t("side.them") : "",
    role,
    technique: typeof args.technique === "string" ? name(args.technique) : "",
    rotation,
    reason: typeof args.reason === "string" ? t(`reason.${args.reason}`) : "",
  });
}
