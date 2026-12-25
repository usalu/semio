/** ⚖️ The footer every screen ends with and the notice behind it: what this client stores and where — on the proctor,
 * in the browser, live among the learners online — in plain words that state only what the code does, and the links to
 * the operator's imprint and privacy policy. The links belong to the site, not to the client: a site passes them in,
 * and each is shown only when it is an absolute http(s) address. While no language is known the footer speaks every
 * offered language at once.
 *
 * @see ../🧭️session/💾️restore/🟦️.ts — the persisted local-only slices the notice names
 * @see ../👥️presence/🟦️.tsx — what is shared live and never stored
 */

import { Suspense, lazy, useState, type ReactElement, type ReactNode } from "react";
import { useSharedBorderFrameRef } from "@semio-tech/ui-react/chrome";
import { BarCell } from "../📚️app/🔘️cells/🟦️.tsx";
import type { CourseLabelKey, CourseLocale, CourseText } from "../🌐️i18n/🟦️.ts";
import { CardIcon } from "../🪟️chrome/🟦️.tsx";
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

export function ExternalLink(props: { readonly href: string; readonly children: ReactNode; readonly external: ReactNode }): ReactElement {
  return (
    <a href={props.href} target="_blank" rel="noopener noreferrer" data-shared-border-cell="" className="course-cell course-footer-link">
      <CardIcon icon="external-link" />
      <span className="course-cell-word" data-word="always">{props.children}</span>
      <span className="sr-only"> ({props.external})</span>
    </a>
  );
}

const PrivacyNotice = lazy(() => import("./🔏️notice/🟦️.tsx").then(({ PrivacyNotice }) => ({ default: PrivacyNotice })));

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
      <div data-shared-border-group="" className="course-footer-row flex min-w-0 flex-1 items-stretch">
      <div className="course-footer-start flex min-w-0 flex-1 items-stretch">{props.children}<span aria-hidden="true" className="course-footer-perch" /></div>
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
      {reading && text !== undefined ? <Suspense fallback={null}><PrivacyNotice legal={legal} text={text} onClose={() => setReading(false)} /></Suspense> : null}
    </footer>
  );
}
