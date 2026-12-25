/** 🪟️ The quiz's pieces of the semio card language, split by owner: the cards (`🧱️cards`), the controls (`🎚️controls`),
 * the record tables (`🧮️records`) and the live region (`🔊️announce`), re-exported here as the one public surface, plus
 * the values of the card language and the view of a page behind an overview card.
 *
 * @see ../../../../../../🔨️modules/🖱️ui/🧱️elements/🃏️OverviewCard/🟦️.tsx — the shared card
 */

import { cn } from "@semio-tech/ui-react/chrome";

export { cn };
export * from "./🔢️values/🟦️.ts";
export * from "./🧱️cards/🟦️.tsx";
export * from "./🎚️controls/🟦️.tsx";
export * from "./💬️dialog/🟦️.tsx";
export * from "./🧮️records/🟦️.tsx";
export * from "./🔊️announce/🟦️.tsx";

/** 👁️ How a page behind a card of the overview is shown: opened full size, or revealed clear while its card is
 * hovered or focused (else blurred behind the glass, inert). */
export interface PaneView {
  readonly opened: boolean;
  readonly revealed: boolean;
}
