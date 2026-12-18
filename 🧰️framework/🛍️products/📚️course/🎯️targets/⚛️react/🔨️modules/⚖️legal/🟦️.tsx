/** ⚖️ The footer every screen ends with and the notice behind it: what this client stores and where — on the proctor,
 * in the browser, live among the learners online — in plain words that state only what the code does, and the links to
 * the operator's imprint and privacy policy. The links belong to the site, not to the client: a site passes them in,
 * and each is shown only when it is an absolute http(s) address. While no language is known the footer speaks every
 * offered language at once.
 *
 * @see ../🧭️session/💾️restore/🟦️.ts — the persisted local-only slices the notice names
 * @see ../👥️presence/🟦️.tsx — what is shared live and never stored
 */

import { useId, useState, type ReactElement, type ReactNode } from "react";
import { OverviewCardAction, SharedBorderRow, useSharedBorderFrameRef } from "@semio-tech/ui-react/chrome";
import { BarCell } from "../📚️app/🔘️cells/🟦️.tsx";
import type { CourseLabelKey, CourseLocale, CourseText } from "../🌐️i18n/🟦️.ts";
import { CardIcon, Dialog } from "../🪟️chrome/🟦️.tsx";
import { EveryLanguage, everyLanguage } from "../🎛️preferences/🟦️.tsx";

/** 📜️ The legal pages of the site that hosts the client: its imprint and its privacy policy, each an absolute URL. */
export interface CourseLegal {
  readonly imprint?: string;
  readonly privacy?: string;
}

/** 🔗️ `url` when it is an absolute http(s) address, else nothing — nothing else is ever rendered as a link. */
export function legalLink(url: string | undefined): string | undefined {
  if (url === undefined) return undefined;
  try {
    const parsed = new URL(url);
    return parsed.protocol === "https:" || parsed.protocol === "http:" ? parsed.href : undefined;
  } catch {
    return undefined;
  }
}

function ExternalLink(props: { readonly href: string; readonly children: ReactNode; readonly external: ReactNode }): ReactElement {
  return (
    <a href={props.href} target="_blank" rel="noopener noreferrer" data-shared-border-cell="" className="course-cell course-footer-link">
      <CardIcon icon="external-link" />
      <span className="course-cell-word" data-word="always">{props.children}</span>
      <span className="sr-only"> ({props.external})</span>
    </a>
  );
}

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

/** 🦶️ The footer of the client: "What is stored" (the {@link PrivacyNotice}) and the site's imprint and privacy
 * policy when it names them, at the end of its row; before them whatever else the client keeps within reach on every
 * screen (`children`: the pets switch). Without a `locale` — no language is known yet — the links are named in every
 * offered language and the notice, which needs one, waits. */
export function LegalFooter(props: { readonly legal: CourseLegal | undefined; readonly locale: CourseLocale | undefined; readonly text: CourseText | undefined; readonly children?: ReactNode }): ReactElement | null {
  const { legal, locale, text } = props;
  const [reading, setReading] = useState(false);
  const frame = useSharedBorderFrameRef<HTMLElement>();
  const imprint = legalLink(legal?.imprint);
  const policy = legalLink(legal?.privacy);
  const label = (key: CourseLabelKey): ReactNode => (text === undefined ? <EveryLanguage label={key} /> : text(key));
  if (text === undefined && imprint === undefined && policy === undefined) return null;
  return (
    <footer ref={frame} data-course-footer="" data-shared-border-frame="" data-shared-border-edges="top" data-level="panel" data-glass-chip="" data-elevation-root="" className="course-footer relative flex shrink-0 items-stretch" lang={locale}>
      <div data-shared-border-group="" className="flex min-w-0 flex-1 items-stretch">
      <div className="course-footer-start flex min-w-0 flex-1 items-stretch">{props.children}</div>
      <nav className="course-footer-end flex items-stretch" aria-label={text === undefined ? everyLanguage("course.legal.label") : text("course.legal.label")}>
        <ul role="list" className="m-0 flex list-none items-stretch p-0">
          {text === undefined ? null : (
            <li className="flex">
              <BarCell icon="lock" label={text("course.legal.privacy")} word="always" onClick={() => setReading(true)}>{text("course.legal.privacyShort")}</BarCell>
            </li>
          )}
          {imprint === undefined ? null : (
            <li data-from="tablet" className="flex">
              <ExternalLink href={imprint} external={label("course.legal.external")}>
                {label("course.legal.imprint")}
              </ExternalLink>
            </li>
          )}
          {policy === undefined ? null : (
            <li data-from="tablet" className="flex">
              <ExternalLink href={policy} external={label("course.legal.external")}>
                {label("course.legal.policy")}
              </ExternalLink>
            </li>
          )}
        </ul>
      </nav>
      </div>
      {reading && text !== undefined ? <PrivacyNotice legal={legal} text={text} onClose={() => setReading(false)} /> : null}
    </footer>
  );
}
