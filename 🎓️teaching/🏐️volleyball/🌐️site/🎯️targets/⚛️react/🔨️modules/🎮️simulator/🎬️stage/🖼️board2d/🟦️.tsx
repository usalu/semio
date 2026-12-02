/** 🖼️ The 2D tactics board of the stage: the library's accessible SVG of the current snapshot, with every label in the reader's language, themed by custom properties and redrawn at most once per frame. The SVG's own `<style>` element is dropped and its one rule lives in the site's CSS, so the release content security policy needs no inline style hash.
 * @see ../../../🔌️library/🎞️timeline/🟦️.ts — the SVG renderer */
import { useMemo, type ReactElement } from "react";
import { renderSceneSvg, type Scene2dTexts, type Snapshot } from "../../../🔌️library/🎞️timeline/🟦️.ts";
import { useSite } from "../../../🧭️context/🟦️.tsx";
import { formatLength } from "../../../🌐️i18n/🟦️.ts";

/** 🖼️ The board of a snapshot; `zones` shows the zone numbers of our half. */
export function Board2D(props: { readonly snapshot: Snapshot; readonly title: string; readonly description: string }): ReactElement {
  const { t, language, preferences } = useSite();
  const { snapshot } = props;
  const texts = useMemo<Scene2dTexts>(() => ({
    title: props.title,
    description: props.description,
    role: (role) => role.toUpperCase(),
    player: (player) => t(player.team === "home" ? "board.player.home" : "board.player.away", { role: t(`role.${player.role.toUpperCase()}`), id: player.number === undefined ? player.id : String(player.number) }),
    zone: (zone) => t("board.zone", { zone }),
    label: (key) => t(key),
    ball: (height) => t("board.ball", { height: formatLength(height, preferences.units, language) }),
    net: t("board.net"),
  }), [t, props.title, props.description, language, preferences.units]);
  const markup = useMemo(() => renderSceneSvg(snapshot, { texts, lang: language, idPrefix: "vb" }).replace(/<defs><style>[^<]*<\/style><\/defs>/u, ""), [snapshot, texts, language]);
  return <div data-volleyball-board2d="" className="h-full min-h-0 w-full [&>svg]:h-full [&>svg]:w-full" dangerouslySetInnerHTML={{ __html: markup }} />;
}
