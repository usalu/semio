/** 📚️ The lessons page: the 5-1 from every role's point of view, the beach pair and the concepts, step by step, each step with a link that sets the simulator to its rotation and role.
 * @see ../🔌️library/📚️catalogs/🟦️.ts — the lessons
 * @see ../🔌️library/🔗️deeplinks/🟦️.ts — "Show in simulator" */
import { useEffect, useState, type ReactElement } from "react";
import { useSite } from "../🧭️context/🟦️.tsx";
import { loadLessons, type Lesson } from "../🔌️library/📚️catalogs/🟦️.ts";
import { lessonHash } from "../🔌️library/🔗️deeplinks/🟦️.ts";
import { Bar, ButtonLink, Cell, Notice, PageFrame, Section, SectionTitle, Tag } from "../🪟️chrome/🟦️.tsx";
import { routePath, type Route } from "../🗺️routing/🟦️.ts";

const KINDS = ["role", "concept", "beach"] as const;

/** 📚️ The lessons page of a route: the list, or one lesson. */
export function LessonsPage(props: { readonly route: Extract<Route, { page: "lessons" }> }): ReactElement {
  const { t, language } = useSite();
  const [lessons, setLessons] = useState<readonly Lesson[] | null>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let live = true;
    loadLessons().then((loaded) => live && setLessons(loaded.lessons), () => live && setFailed(true));
    return () => void (live = false);
  }, []);
  const lesson = lessons?.find((candidate) => candidate.id === props.route.id);
  if (lesson !== undefined) {
    return (
      <PageFrame page="lesson" title={lesson.title[language]} lede={lesson.summary[language]} eyebrow={t(`lessons.kind.${lesson.kind}`)} actions={<ButtonLink href={routePath({ page: "lessons" })} icon="arrow-left" variant="quiet">{t("lessons.all")}</ButtonLink>}>
        <Section aria-labelledby="lesson-steps">
          <SectionTitle id="lesson-steps">{t("lessons.steps")}</SectionTitle>
          <ol className="m-0 list-none p-0">
            {lesson.steps.map((step, index) => (
              <li key={step.id} data-shared-border-cell="" className="flex flex-col gap-single p-double sm:p-4">
                <h3 className="m-0 font-serif text-base"><span className="font-mono text-xs text-muted-foreground">{index + 1}. </span>{step.title[language]}</h3>
                <p className="m-0 max-w-[70ch] text-sm leading-normal">{step.text[language]}</p>
                <Bar below="never" className="self-start"><ButtonLink grouped href={lessonHash(step.state, lesson.role)} icon="play" variant="quiet">{t("action.showInSimulator")}</ButtonLink></Bar>
              </li>
            ))}
          </ol>
        </Section>
        {lesson.responsibilities === undefined ? null : (
          <Section aria-labelledby="lesson-duties">
            <SectionTitle id="lesson-duties">{t("lessons.responsibilities")}</SectionTitle>
            {lesson.responsibilities.map((duty) => (
              <Cell key={duty.phase} className="flex-col items-start">
                <h3 className="m-0 font-serif text-sm">{t(`phase.${duty.phase}`)}</h3>
                <ul className="m-0 ps-5 text-sm leading-normal">{duty.items.map((item) => <li key={item[language]}>{item[language]}</li>)}</ul>
                <ButtonLink href={lessonHash(duty.state, lesson.role)} icon="play" variant="quiet">{t("action.showInSimulator")}</ButtonLink>
              </Cell>
            ))}
          </Section>
        )}
        {lesson.mistakes === undefined ? null : (
          <Section aria-labelledby="lesson-mistakes">
            <SectionTitle id="lesson-mistakes">{t("lessons.mistakes")}</SectionTitle>
            <Cell className="flex-col items-start"><ul className="m-0 ps-5 text-sm leading-normal">{lesson.mistakes.map((item) => <li key={item[language]}>{item[language]}</li>)}</ul></Cell>
          </Section>
        )}
      </PageFrame>
    );
  }
  return (
    <PageFrame page="lessons" title={t("lessons.title")} lede={t("lessons.lede")}>
      {failed ? <Notice kind="error" title={t("state.failed")} /> : null}
      {lessons === null && !failed ? <Notice kind="loading" title={t("state.loading")} /> : null}
      {lessons !== null && props.route.id !== undefined ? <Notice kind="empty" title={t("lessons.unknown")} /> : null}
      {lessons === null ? null : KINDS.map((kind) => (
        <Section key={kind} aria-labelledby={`lessons-${kind}`}>
          <SectionTitle id={`lessons-${kind}`}>{t(`lessons.kind.${kind}`)}</SectionTitle>
          <ul className="m-0 list-none p-0">
            {lessons.filter((candidate) => candidate.kind === kind).map((item) => (
              <li key={item.id} data-shared-border-cell="" className="flex flex-col gap-single p-double sm:p-4">
                <h3 className="m-0 font-serif text-base"><a href={routePath({ page: "lessons", id: item.id })} className="text-inherit hover:underline">{item.title[language]}</a></h3>
                <p className="m-0 max-w-[70ch] text-sm leading-normal text-muted-foreground">{item.summary[language]}</p>
                <div className="flex flex-wrap gap-single"><Tag>{item.system === "5-1" ? t("discipline.indoor") : t("discipline.beach")}</Tag>{item.role === undefined ? null : <Tag>{item.role}</Tag>}<Tag>{t("lessons.stepCount", { count: item.steps.length })}</Tag></div>
              </li>
            ))}
          </ul>
        </Section>
      ))}
    </PageFrame>
  );
}
