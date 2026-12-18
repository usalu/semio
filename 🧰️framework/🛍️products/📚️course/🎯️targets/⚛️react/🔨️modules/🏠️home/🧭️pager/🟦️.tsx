/** 🧭️ The neighbours of an opened page in reading order (the pages of its overview that are open to the learner), which its frame shows as footer chips.
 * @see ../🟦️.tsx — the overview that hosts the pages */
import type { PageSiblings } from "../../🪟️chrome/🟦️.tsx";
import type { CourseText } from "../../🌐️i18n/🟦️.ts";

/** 🎯️ A page a pager points at and what it is called. */
export interface PagerTarget {
  readonly page: string;
  readonly title: string;
}

/** 🔭️ The page before and the page after `page` among `pages` (reading order), skipping pages `open` refuses; a missing neighbour is absent. */
export function pagerNeighbours(pages: readonly string[], page: string, open: (page: string) => boolean, title: (page: string) => string): { readonly previous?: PagerTarget; readonly next?: PagerTarget } {
  const index = pages.indexOf(page);
  if (index < 0) return {};
  const find = (step: -1 | 1): PagerTarget | undefined => {
    for (let at = index + step; at >= 0 && at < pages.length; at += step) if (open(pages[at]!)) return { page: pages[at]!, title: title(pages[at]!) };
    return undefined;
  };
  const previous = find(-1);
  const next = find(1);
  return { ...(previous === undefined ? {} : { previous }), ...(next === undefined ? {} : { next }) };
}

/** 🧩️ The siblings a page frame shows at its end, from the neighbours and the texts of the overview. */
export function pageSiblings(neighbours: { readonly previous?: PagerTarget; readonly next?: PagerTarget }, open: (page: string) => void, text: CourseText): PageSiblings {
  return { ...neighbours, open, label: text("course.home.pagerLabel"), previousLabel: (title) => text("course.home.previousPage", { title }), nextLabel: (title) => text("course.home.nextPage", { title }) };
}
