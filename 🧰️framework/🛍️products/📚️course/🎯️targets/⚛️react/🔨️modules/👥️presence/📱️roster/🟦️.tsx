/** 📱️ The popover of the phone roster, a chunk of its own: the popover and its cells stay out of the entry script, and the roster cell stands in for it until it has arrived.
 *
 * @see ../🟦️.tsx — `PhoneRoster`, the cell that opens it */

import type { ReactElement } from "react";
import { Popover, PopoverContent, PopoverTrigger, Scrollable, SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react/chrome";
import type { CourseView } from "@semio-tech/course";
import type { CourseLocale, CourseText } from "../../🌐️i18n/🟦️.ts";
import { CardIcon } from "../../🪟️chrome/🟦️.tsx";
import { OnlineMark, usePresenceView } from "../🟦️.tsx";
import { placeText } from "../👁️view/🟦️.ts";

/** 🧩️ `trigger` opening the roster popover, spanning the screen up from the `rise` px the footer's top edge stands above the window's bottom. */
export function RosterPopover(props: { readonly trigger: ReactElement; readonly open: boolean; readonly onOpenChange: (open: boolean) => void; readonly rise: number; readonly course?: CourseView; readonly text: CourseText; readonly locale: CourseLocale; readonly following?: string; readonly onFollow: (tag: string) => void; readonly onStop: () => void }): ReactElement {
  const { trigger, open, onOpenChange, rise, text, locale, course, following, onFollow, onStop } = props;
  const { roster, me, colours } = usePresenceView();
  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <PopoverTrigger asChild>{trigger}</PopoverTrigger>
      <PopoverContent side="top" align="start" sideOffset={0} collisionPadding={0} style={{ left: 0, right: 0, top: "auto", bottom: rise, width: "100dvw", maxWidth: "100dvw", borderInlineWidth: 0, borderBottomWidth: 0 }} aria-label={text("course.presence.whoIsWhere")} data-presence-menu="" className="course-popover">
        <Scrollable className="max-h-[60dvh]">
          <SharedBorderRow as="ul" framed={false} role="list" orientation="vertical" className="m-0 list-none p-0">
            {following === undefined ? null : (
              <SharedBorderRowCell as="li" className="p-0"><button type="button" data-follow-stop="" onClick={() => { onStop(); onOpenChange(false); }} className="course-cell course-popover-action course-popover-person w-full"><CardIcon icon="x" />{text("course.presence.stopFollowing")}</button></SharedBorderRowCell>
            )}
            {(roster?.learners ?? []).map((learner) => {
              const own = learner.tag === me;
              const label = `${learner.display}${own ? ` (${text("course.presence.you")})` : ""}`;
              const where = `${placeText(learner.place, course, text, locale)}${learner.active ? "" : ` (${text("course.presence.away")})`}`;
              const body = <><OnlineMark colour={colours.get(learner.tag) ?? 0} text={text} /><span className="course-name min-w-0 flex-1 text-left">{label}<span className="block text-muted-foreground">{where}</span></span></>;
              return (
                <SharedBorderRowCell as="li" key={learner.tag} className="p-0">
                  {own ? <span className="course-cell course-popover-action course-popover-person w-full">{body}</span> : (
                    <button type="button" data-follow-user={learner.tag} aria-label={text("course.presence.follow", { name: learner.display })} aria-pressed={following === learner.tag} disabled={learner.view === undefined} onClick={() => { onFollow(learner.tag); onOpenChange(false); }} className="course-cell course-popover-action course-popover-person w-full disabled:cursor-default disabled:text-muted-foreground">{body}</button>
                  )}
                </SharedBorderRowCell>
              );
            })}
          </SharedBorderRow>
        </Scrollable>
      </PopoverContent>
    </Popover>
  );
}
