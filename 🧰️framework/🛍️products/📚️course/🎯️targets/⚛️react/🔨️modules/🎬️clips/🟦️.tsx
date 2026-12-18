/** 📽️ Learning clips are short videos hosted on other sites: a card per clip on the clips page with its poster and,
 * behind it, a page with the poster larger. A clip whose address for the learner's language is not known yet shows its poster
 * and says it is coming soon; one that has it links to that site in a tab of its own.
 * @see ../🏠️home/🟦️.tsx — the overview that hosts the cards and pages
 * @see ../../../../🧬️schema/🔣️.json — `Clip`, the contract of a clip and where its address goes */
import { createContext, useContext, useId, type ReactElement, type ReactNode } from "react";
import type { Clip } from "@semio-tech/course";
import { localized, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { Icon, SharedBorderRow, cn, overviewCardChipClass } from "@semio-tech/ui-react/chrome";
import { BodyButton, BodyLink, CELL, CourseCard, Glyph, PageFrame, PageHeader } from "../🪟️chrome/🟦️.tsx";
import { PRESENCE_ANCHORS } from "../👥️presence/👁️view/🟦️.ts";
import { HOME_PAGES } from "../🧭️session/🧮️state/🟦️.ts";
import type { CourseSession } from "../🧭️session/🟦️.ts";

/** 🖼️ The built URL of every poster the site ships, by the file name a clip names. */
export type ClipPosters = Readonly<Record<string, string>>;

const ClipPostersContext = createContext<ClipPosters>({});

/** 🎁️ Hands the posters of the site's build to every clip below. */
export function ClipPostersProvider(props: { readonly posters: ClipPosters | undefined; readonly children: ReactNode }): ReactElement {
  return <ClipPostersContext.Provider value={props.posters ?? {}}>{props.children}</ClipPostersContext.Provider>;
}

/** 🔗️ Where a clip is hosted for `locale`; `undefined` while it is not hosted in that language. */
export function clipUrl(clip: Clip, locale: CourseLocale): string | undefined {
  return clip.urls?.[locale];
}

/** 🖼️ The poster of a clip in a 16:9 frame, edge to edge: its picture (`url` once the site's build has it), else the clip's emoji, with the play triangle; `strip` caps it at 10 rem as the preview strip of a tile, `link` makes the play triangle the link to the hosted clip. */
function Poster(props: { readonly clip: Clip; readonly enabled?: boolean; readonly strip?: boolean; readonly link?: { readonly href: string; readonly label: string } }): ReactElement {
  const posters = useContext(ClipPostersContext);
  const url = props.enabled === false ? undefined : posters[props.clip.poster.file];
  const play = <Icon icon="play" size={24} />;
  return (
    <div data-clip-poster="" data-strip={props.strip ? "" : undefined} className="course-poster">
      {url === undefined ? <Glyph emoji={props.clip.emoji} className="text-2xl" /> : <img src={url} alt="" width={640} height={360} loading="lazy" decoding="async" />}
      {props.link === undefined ? <span aria-hidden="true" className="course-poster-play">{play}</span> : <a href={props.link.href} target="_blank" rel="noopener noreferrer" aria-label={props.link.label} className="course-poster-play">{play}</a>}
    </div>
  );
}

function Soon(props: { readonly text: CourseText }): ReactElement {
  return <span data-clip-state="soon" className="inline-flex items-center gap-single"><Icon icon="clock" size={16} />{props.text("course.clips.soon")}</span>;
}

function watchLabel(clip: Clip, locale: CourseLocale, text: CourseText): string {
  return text("course.clips.watchTitle", { title: localized(clip.title, locale) });
}

/** 🎞️ The preview of the clips tile: the poster of the first clip that has one as a 16:9 strip with the play glyph or, while no poster is there, the emoji of the first six clips in a row, and under it how many clips there are and whether the first one is hosted yet. */
export function ClipsPreview(props: { readonly clips: readonly Clip[]; readonly locale: CourseLocale; readonly text: CourseText }): ReactElement | null {
  const posters = useContext(ClipPostersContext);
  const first = props.clips[0];
  if (first === undefined) return null;
  const shown = props.clips.find((clip) => posters[clip.poster.file] !== undefined);
  return (
    <>
      {shown === undefined ? <span {...CELL} aria-hidden="true" className="course-preview-emoji course-pad-cell course-preview-wide">{props.clips.slice(0, 6).map((clip) => <Glyph key={clip.id} emoji={clip.emoji} />)}</span> : <div {...CELL} className="course-preview-wide"><Poster clip={shown} strip /></div>}
      <span {...CELL} className="course-preview-link course-preview-caption">{props.text("course.home.clipCount", { count: props.clips.length })}{clipUrl(first, props.locale) === undefined ? ` · ${props.text("course.clips.soon")}` : ""}</span>
    </>
  );
}

function Watch(props: { readonly clip: Clip; readonly locale: CourseLocale; readonly text: CourseText; readonly primary?: boolean; readonly cell?: boolean }): ReactElement | null {
  const url = clipUrl(props.clip, props.locale);
  return url === undefined ? null : props.cell === true ? <BodyLink icon="external-link" primary={props.primary} external href={url} label={watchLabel(props.clip, props.locale, props.text)}>{props.text("course.clips.watch")}</BodyLink> : <a href={url} target="_blank" rel="noopener noreferrer" aria-label={watchLabel(props.clip, props.locale, props.text)} className={cn(overviewCardChipClass, "text-muted-foreground no-underline hover:text-foreground")}><Icon icon="external-link" size="small" />{props.text("course.clips.watch")}</a>;
}

/** 🃏️ The tile of a clip on the clips page: its 16:9 poster, the title with the emoji plate, the topic as caption and, under the poster rather than on it, the tag that says it is coming soon; a hosted clip has the action that opens it. The title opens the clip's page (`#<clip>`), which holds the description. */
export function ClipCardView(props: { readonly clip: Clip; readonly locale: CourseLocale; readonly text: CourseText; readonly topic?: string; readonly revealed?: boolean; readonly onOpen?: () => void; readonly showPoster?: boolean }): ReactElement {
  const { clip, locale, text, revealed, onOpen } = props;
  const id = useId();
  const hosted = clipUrl(clip, locale) !== undefined;
  return (
    <CourseCard
      id={id}
      card={`clip:${clip.id}`}
      anchor={PRESENCE_ANCHORS.home(clip.id)}
      href={onOpen === undefined ? undefined : `#${clip.id}`}
      onOpen={onOpen}
      revealed={revealed}
      icon={<Glyph emoji={clip.emoji} />}
      title={localized(clip.title, locale)}
      status={hosted ? undefined : <Soon text={text} />}
      summary={props.topic === undefined ? undefined : text("course.clips.topic", { topic: props.topic })}
      lead={<Poster clip={clip} enabled={props.showPoster} strip />}
      footerLeft={hosted ? <Watch clip={clip} locale={locale} text={text} /> : undefined}
    />
  );
}

/** 📄️ The page of a clip: the title chip with the clip's title, the poster as the player frame (16:9, at most 56 rem, edge to edge; its play triangle opens the hosted clip in a tab of its own, or the cell says it is coming soon), the description at the reading measure and the actions as one row of cells. The next and the previous clip are the footer chips of the frame. */
export function ClipPage(props: { readonly clip: Clip; readonly session: CourseSession; readonly locale: CourseLocale; readonly text: CourseText; readonly topic?: string }): ReactElement {
  const { clip, session, locale, text } = props;
  const url = clipUrl(clip, locale);
  const title = localized(clip.title, locale);
  return (
    <PageFrame page={`clip:${clip.id}`}>
      <PageHeader icon={<Glyph emoji={clip.emoji} />} title={title} caption={props.topic === undefined ? undefined : text("course.clips.topic", { topic: props.topic })} headingLevel={1} focusable />
      <div {...CELL} className="course-clip-player">
        <Poster clip={clip} link={url === undefined ? undefined : { href: url, label: watchLabel(clip, locale, text) }} />
        {url === undefined ? <span {...CELL} className="course-card-status course-pad-cell"><Soon text={text} /></span> : null}
      </div>
      <p {...CELL} className="course-measure course-prose course-pad-cell m-0">{localized(clip.description, locale)}</p>
      <SharedBorderRow wrap className="course-actions-row">
        <Watch clip={clip} locale={locale} text={text} primary cell />
        <BodyButton icon="arrow-left" onClick={() => session.open({ screen: "home", page: HOME_PAGES.clips })}>{text("course.clips.back")}</BodyButton>
      </SharedBorderRow>
    </PageFrame>
  );
}
