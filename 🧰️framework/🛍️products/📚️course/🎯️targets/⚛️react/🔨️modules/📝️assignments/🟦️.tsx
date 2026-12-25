/** 📝️ Assignments are the course's ungraded exercises: a tile per assignment on the assignments page and, behind it, the
 * PDF in the learner's language, with a download, a tab of its own and the way back. A wide, fine-pointer screen also shows an inline preview.
 * @see ../🏠️home/🟦️.tsx — the overview that hosts the cards and pages
 * @see ../../../../🧬️schema/🔣️.json — `Assignment`, the contract of an exercise */
import { useId, type ReactElement } from "react";
import { courseRelease, type Assignment, type CourseView } from "@semio-tech/course";
import { Badge, Icon, SharedBorderRow, cn, overviewCardChipClass, UI_MOBILE_MEDIA_QUERY, useMediaQuery } from "@semio-tech/ui-react/chrome";
import { localized, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { BodyButton, BodyLink, CELL, CourseCard, Glyph, PageFrame, PageHeader, ROW, RowLink } from "../🪟️chrome/🟦️.tsx";
import { PHONE_LAYOUT_QUERY } from "../📚️app/🫥️bars/🟦️.ts";
import { releaseDate } from "../🔓️access/🟦️.tsx";
import { PRESENCE_ANCHORS } from "../👥️presence/👁️view/🟦️.ts";
import { HOME_PAGES } from "../🧭️session/🧮️state/🟦️.ts";
import type { CourseSession } from "../🧭️session/🟦️.ts";

const VIEWER = "course-viewer";

/** 📍️ Where the site serves the PDF of an assignment in `locale`, from its own origin. */
export function assignmentUrl(assignment: Assignment, locale: CourseLocale): string {
  return `/assignments/${assignment.documents[locale].file}`;
}

/** 📝️ The preview of the assignments tile: the two newest exercises (the latest release first) as rows of the title, the "PDF" tag and the date they open, and how many there are. */
export function AssignmentsPreview(props: { readonly assignments: readonly Assignment[]; readonly course: CourseView; readonly locale: CourseLocale; readonly text: CourseText }): ReactElement | null {
  const { assignments, course, locale, text } = props;
  if (assignments.length === 0) return null;
  const released = (assignment: Assignment): number => courseRelease(course, assignment.id) ?? Number.NEGATIVE_INFINITY;
  const newest = assignments.map((assignment, index) => ({ assignment, index })).sort((a, b) => released(b.assignment) - released(a.assignment) || b.index - a.index).slice(0, 2);
  return (
    <>
      <ul role="list" {...ROW} className="course-preview-list course-preview-wide">
        {newest.map(({ assignment }) => {
          const date = releaseDate(courseRelease(course, assignment.id), locale);
          return (
            <li key={assignment.id} {...ROW} className="course-preview-row">
              <span {...CELL} className="course-preview-link">
              <span className="course-preview-line">
                <Glyph emoji={assignment.emoji} />
                <span className="course-preview-name">{localized(assignment.title, locale)}</span>
                <Badge text={text("course.assignments.pdf")} />
              </span>
              {date === undefined ? null : <span className="course-preview-caption">{text("course.home.fromDate", { date })}</span>}
              </span>
            </li>
          );
        })}
      </ul>
      <span {...CELL} className="course-preview-more course-preview-wide">{text("course.home.assignmentCount", { count: assignments.length })}</span>
    </>
  );
}

/** 🃏️ The tile of an assignment on the assignments page: its emoji plate, title with the "PDF" tag and description, the date it opens if scheduled, a direct download (on a phone a primary row as wide as the tile, else a footer chip) and the way to its page (`#<assignment>`, the title). */
export function AssignmentCardView(props: { readonly assignment: Assignment; readonly locale: CourseLocale; readonly text: CourseText; readonly revealed?: boolean; readonly onOpen?: () => void; readonly release?: string }): ReactElement {
  const { assignment, locale, text, revealed, onOpen } = props;
  const id = useId();
  const file = assignment.documents[locale].file;
  const phone = useMediaQuery(PHONE_LAYOUT_QUERY);
  return (
    <CourseCard
      id={id}
      card={`assignment:${assignment.id}`}
      anchor={PRESENCE_ANCHORS.home(assignment.id)}
      href={onOpen === undefined ? undefined : `#${assignment.id}`}
      onOpen={onOpen}
      revealed={revealed}
      icon={<Glyph emoji={assignment.emoji} />}
      title={localized(assignment.title, locale)}
      status={<Badge text={text("course.assignments.pdf")} />}
      summary={localized(assignment.description, locale)}
      preview={phone || props.release === undefined ? undefined : <span {...CELL} className="course-preview-link course-preview-caption">{text("course.home.fromDate", { date: props.release })}</span>}
      footerLeft={phone ? undefined : <a href={assignmentUrl(assignment, locale)} download={file} className={cn(overviewCardChipClass, "text-muted-foreground no-underline hover:text-foreground")}><Icon icon="download" size="small" />{text("course.assignments.download")}</a>}
    >
      {phone ? <RowLink icon="download" primary href={assignmentUrl(assignment, locale)} download={file}>{text("course.assignments.download")}</RowLink> : null}
      {phone && props.release !== undefined ? <span {...CELL} className="course-preview-link course-preview-caption">{text("course.home.fromDate", { date: props.release })}</span> : null}
    </CourseCard>
  );
}

/** 📄️ The page of an assignment: the header with the exercise's title, its description at the reading measure, the actions (on a phone the download is the primary one and each action takes the whole width; on a tablet the tab of its own is; on a wide fine-pointer screen, where the PDF is shown inline, the download is) and, only there and only once opened, the PDF's inline preview. */
export function AssignmentPage(props: { readonly assignment: Assignment; readonly session: CourseSession; readonly locale: CourseLocale; readonly text: CourseText; readonly opened: boolean }): ReactElement {
  const { assignment, session, locale, text, opened } = props;
  const openSeparately = useMediaQuery(`${UI_MOBILE_MEDIA_QUERY}, (pointer: coarse)`);
  const phone = useMediaQuery(PHONE_LAYOUT_QUERY);
  const title = localized(assignment.title, locale);
  const url = assignmentUrl(assignment, locale);
  return (
    <PageFrame page={`assignment:${assignment.id}`}>
      <PageHeader icon={<Glyph emoji={assignment.emoji} />} title={title} caption={text("course.assignments.exercise")} headingLevel={1} focusable />
      <p {...CELL} className="course-measure course-prose course-pad-cell m-0">{localized(assignment.description, locale)}</p>
      <SharedBorderRow wrap role="group" aria-label={text("course.assignments.viewerTitle", { title })} className="course-actions-row">
        <BodyLink icon="download" primary={phone || !openSeparately} href={url} download={assignment.documents[locale].file}>{text("course.assignments.download")}</BodyLink>
        <BodyLink icon="external-link" primary={!phone && openSeparately} href={url} external>{text("course.assignments.newTab")}</BodyLink>
        <BodyButton icon="arrow-left" onClick={() => session.open({ screen: "home", page: HOME_PAGES.assignments })}>{text("course.assignments.back")}</BodyButton>
      </SharedBorderRow>
      {openSeparately ? null : (
        <>
          {opened ? <iframe key={url} src={`${url}#view=FitH`} title={text("course.assignments.viewerTitle", { title })} lang={locale} className={VIEWER} /> : <div aria-hidden="true" data-assignment-viewer="waiting" className={VIEWER} />}
          <p {...CELL} className="course-preview-caption course-pad-cell m-0">{text("course.assignments.fallback")}</p>
        </>
      )}
    </PageFrame>
  );
}
