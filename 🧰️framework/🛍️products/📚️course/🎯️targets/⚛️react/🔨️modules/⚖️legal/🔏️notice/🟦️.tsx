/** 🔏️ The privacy notice dialog of the footer: a chunk of its own that only a visitor who asks what is stored downloads.
 *
 * @see ../🟦️.tsx — the footer that opens it
 */

import { useId, type ReactElement } from "react";
import { OverviewCardAction, SharedBorderRow } from "@semio-tech/ui-react/chrome";
import type { CourseText } from "../../🌐️i18n/🟦️.ts";
import { CardIcon, Dialog } from "../../🪟️chrome/🟦️.tsx";
import { ExternalLink, legalLink, type CourseLegal } from "../🟦️.tsx";

/** 🔏️ What the client stores, as a dialog: the proctor's records and what of them is public, this browser's storage,
 * what is only shown live — and, when the site names them, where to ask and what else to read. */
export function PrivacyNotice(props: { readonly legal: CourseLegal | undefined; readonly text: CourseText; readonly onClose: () => void }): ReactElement {
  const { legal, text, onClose } = props;
  const id = useId();
  const imprint = legalLink(legal?.imprint);
  const policy = legalLink(legal?.privacy);
  return (
    <Dialog
      id={`${id}-title`}
      role="dialog"
      wide
      icon={<CardIcon icon="info" />}
      title={text("course.legal.privacyTitle")}
      describedBy={`${id}-body`}
      onEscape={onClose}
      footerRight={
        <OverviewCardAction primary data-autofocus="" onClick={onClose}>
     {text("course.app.close")}
    </OverviewCardAction>
      }
    >
      <div id={`${id}-body`} className="flex flex-col gap-double text-sm leading-normal">
        <p className="m-0">{text("course.legal.server")}</p>
        <p className="m-0">{text("course.legal.browser")}</p>
        <p className="m-0">{text("course.legal.presence")}</p>
        <p className="m-0">{text("course.identity.forFun")}</p>
        {imprint === undefined ? null : <p className="m-0">{text("course.legal.contact")}</p>}
      </div>
      {imprint === undefined && policy === undefined ? null : (
        <SharedBorderRow wrap>
          {imprint === undefined ? null : (
            <ExternalLink href={imprint} external={text("course.legal.external")}>
              {text("course.legal.imprint")}
            </ExternalLink>
          )}
          {policy === undefined ? null : (
            <ExternalLink href={policy} external={text("course.legal.external")}>
              {text("course.legal.policy")}
            </ExternalLink>
          )}
        </SharedBorderRow>
      )}
    </Dialog>
  );
}
