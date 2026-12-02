/** 📜️ The rules page: the rulebook of a discipline from the catalog, searchable, with links to scenes the simulator can represent.
 * @see ../🔌️library/📚️catalogs/🟦️.ts — the rulebook
 * @see ../🔌️library/🔗️deeplinks/🟦️.ts — "Show in simulator" */
import { useEffect, useMemo, useState, type ReactElement } from "react";
import { useSite } from "../🧭️context/🟦️.tsx";
import { loadRulebook, type Rulebook } from "../🔌️library/📚️catalogs/🟦️.ts";
import { sceneHash } from "../🔌️library/🔗️deeplinks/🟦️.ts";
import { Bar, ButtonLink, Cell, Notice, PageFrame, Section, SectionTitle, Segmented, Tag, TextField, SharedBorderRow } from "../🪟️chrome/🟦️.tsx";
import { routePath, useAddress, type Route } from "../🗺️routing/🟦️.ts";
import type { Discipline } from "../🔌️library/🟦️.ts";

/** 📜️ The rules page of a route. */
export function RulesPage(props: { readonly route: Extract<Route, { page: "rules" }> }): ReactElement {
  const { t, language } = useSite();
  const { navigate } = useAddress();
  const discipline: Discipline = props.route.discipline ?? "indoor";
  const [book, setBook] = useState<Rulebook | null>(null);
  const [failed, setFailed] = useState(false);
  const [query, setQuery] = useState("");
  useEffect(() => {
    let live = true;
    setBook(null);
    setFailed(false);
    loadRulebook(discipline).then((loaded) => live && setBook(loaded), () => live && setFailed(true));
    return () => void (live = false);
  }, [discipline]);
  useEffect(() => {
    if (book === null || props.route.id === undefined) return;
    document.getElementById(`rule-${props.route.id}`)?.scrollIntoView({ block: "center" });
  }, [book, props.route.id]);
  const needle = query.trim().toLowerCase();
  const sections = useMemo(() => (book?.sections ?? []).map((section) => ({ ...section, rules: section.rules.filter((rule) => needle === "" || `${rule.title[language]} ${rule.explanation[language]} ${rule.rule}`.toLowerCase().includes(needle)) })).filter((section) => section.rules.length > 0), [book, needle, language]);
  const count = sections.reduce((sum, section) => sum + section.rules.length, 0);
  return (
    <PageFrame page="rules" title={t("rules.title")} lede={book === null ? t("rules.lede") : `${book.edition[language]} · ${t("rules.lede")}`}>
      <Segmented label={t("discipline.label")} value={discipline} onChange={(next) => navigate(routePath({ page: "rules", discipline: next }))} options={[{ value: "indoor", label: t("discipline.indoor") }, { value: "beach", label: t("discipline.beach") }]} />
      <SharedBorderRow as="form" role="search" aria-label={t("rules.search")} onSubmit={(event) => event.preventDefault()}>
        <TextField label={t("rules.search")} type="search" value={query} onChange={setQuery} placeholder={t("rules.searchPlaceholder")} />
      </SharedBorderRow>
      {failed ? <Notice kind="error" title={t("state.failed")} actions={<ButtonLink href={routePath({ page: "rules", discipline })} icon="rotate-ccw">{t("action.retry")}</ButtonLink>} /> : null}
      {book === null && !failed ? <Notice kind="loading" title={t("state.loading")} /> : null}
      {book !== null && count === 0 ? <Notice kind="empty" title={t("rules.empty")} /> : null}
      {book === null ? null : <Cell role="status" className="text-xs text-muted-foreground">{t("rules.count", { count })}</Cell>}
      {sections.map((section) => (
        <Section key={section.id} aria-labelledby={`section-${section.id}`}>
          <SectionTitle id={`section-${section.id}`}>{section.title[language]}</SectionTitle>
          {section.rules.map((rule) => {
            const scene = sceneHash(discipline, rule);
            return (
            <article key={rule.id} id={`rule-${rule.id}`} aria-labelledby={`rule-title-${rule.id}`} data-shared-border-cell="" className="flex flex-col gap-single p-double sm:p-4">
              <div className="flex flex-wrap items-baseline gap-double">
                <Tag title={t("rules.number")}>{rule.rule}</Tag>
                <h3 id={`rule-title-${rule.id}`} className="m-0 font-serif text-base">{rule.title[language]}</h3>
              </div>
              <p className="m-0 max-w-[70ch] text-sm leading-normal">{rule.explanation[language]}</p>
              <Bar below="never" className="self-start">
                {scene === null ? null : <ButtonLink grouped href={scene} icon="play" variant="quiet">{t("action.showInSimulator")}</ButtonLink>}
                <ButtonLink grouped href={routePath({ page: "rules", discipline, id: rule.id })} icon="link" variant="quiet" aria-label={t("action.linkToRule", { rule: rule.rule })}>{t("action.link")}</ButtonLink>
              </Bar>
            </article>
          ); })}
        </Section>
      ))}
    </PageFrame>
  );
}
