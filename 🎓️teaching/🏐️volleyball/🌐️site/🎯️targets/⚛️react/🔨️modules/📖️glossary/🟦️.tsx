/** 📖️ The glossary page: every term of the catalog in the reader's language, searchable and deep-linkable, grouped by initial letter.
 * @see ../🔌️library/📚️catalogs/🟦️.ts — the glossary */
import { useEffect, useMemo, useState, type ReactElement } from "react";
import { useSite } from "../🧭️context/🟦️.tsx";
import { loadLessons, type Term } from "../🔌️library/📚️catalogs/🟦️.ts";
import { Cell, Notice, PageFrame, Section, SectionTitle, SharedBorderRow, TextField } from "../🪟️chrome/🟦️.tsx";
import { routePath, type Route } from "../🗺️routing/🟦️.ts";

/** 📖️ The glossary page of a route. */
export function GlossaryPage(props: { readonly route: Extract<Route, { page: "glossary" }> }): ReactElement {
  const { t, language } = useSite();
  const [terms, setTerms] = useState<readonly Term[] | null>(null);
  const [failed, setFailed] = useState(false);
  const [query, setQuery] = useState("");
  useEffect(() => {
    let live = true;
    loadLessons().then((loaded) => live && setTerms(loaded.glossary), () => live && setFailed(true));
    return () => void (live = false);
  }, []);
  useEffect(() => {
    if (terms === null || props.route.term === undefined) return;
    document.getElementById(`term-${props.route.term}`)?.scrollIntoView({ block: "center" });
  }, [terms, props.route.term]);
  const needle = query.trim().toLowerCase();
  const groups = useMemo(() => {
    const collator = new Intl.Collator(language);
    const matching = (terms ?? []).filter((term) => needle === "" || `${term.term[language]} ${term.definition[language]}`.toLowerCase().includes(needle)).sort((a, b) => collator.compare(a.term[language], b.term[language]));
    const byLetter = new Map<string, Term[]>();
    for (const term of matching) {
      const letter = term.term[language].charAt(0).toLocaleUpperCase(language);
      byLetter.set(letter, [...(byLetter.get(letter) ?? []), term]);
    }
    return [...byLetter.entries()];
  }, [terms, needle, language]);
  const count = groups.reduce((sum, [, list]) => sum + list.length, 0);
  return (
    <PageFrame page="glossary" title={t("glossary.title")} lede={t("glossary.lede")}>
      <SharedBorderRow as="form" role="search" aria-label={t("glossary.search")} onSubmit={(event) => event.preventDefault()}>
        <TextField label={t("glossary.search")} type="search" value={query} onChange={setQuery} placeholder={t("glossary.searchPlaceholder")} />
      </SharedBorderRow>
      {failed ? <Notice kind="error" title={t("state.failed")} /> : null}
      {terms === null && !failed ? <Notice kind="loading" title={t("state.loading")} /> : null}
      {terms !== null && count === 0 ? <Notice kind="empty" title={t("glossary.empty")} /> : null}
      {terms === null ? null : <Cell role="status" className="text-xs text-muted-foreground">{t("glossary.count", { count })}</Cell>}
      {groups.map(([letter, list]) => (
        <Section key={letter} aria-labelledby={`letter-${letter}`}>
          <SectionTitle id={`letter-${letter}`}>{letter}</SectionTitle>
          <dl className="m-0">
            {list.map((term) => (
              <div key={term.id} id={`term-${term.id}`} data-shared-border-cell="" data-current={props.route.term === term.id ? "" : undefined} className="flex flex-col gap-single p-double sm:p-4">
                <dt className="font-serif text-base"><a href={routePath({ page: "glossary", term: term.id })} className="text-inherit hover:underline">{term.term[language]}</a></dt>
                <dd className="m-0 max-w-[70ch] text-sm leading-normal">{term.definition[language]}</dd>
              </div>
            ))}
          </dl>
        </Section>
      ))}
    </PageFrame>
  );
}
