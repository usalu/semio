/** 🧭️ The site context: the reader's language and translator, the persisted store and the effective accessibility choices every page reads.
 * @see ../💾️persistence/🟦️.ts — the store
 * @see ../🌐️i18n/🟦️.ts — the translator */
import { createContext, useContext, type ReactElement, type ReactNode } from "react";
import type { Language, Translate } from "../🌐️i18n/🟦️.ts";
import { useSiteState, type Preferences, type SiteStore } from "../💾️persistence/🟦️.ts";

/** 🧭️ What every page reads. */
export type SiteContextValue = { readonly language: Language; readonly t: Translate; readonly store: SiteStore; readonly preferences: Preferences; readonly reducedMotion: boolean; readonly touch: boolean };

const Context = createContext<SiteContextValue | null>(null);

/** 🧭️ Provides the context to the pages. */
export function SiteProvider(props: { readonly language: Language; readonly t: Translate; readonly store: SiteStore; readonly reducedMotion: boolean; readonly touch: boolean; readonly children: ReactNode }): ReactElement {
  const state = useSiteState(props.store);
  return <Context.Provider value={{ language: props.language, t: props.t, store: props.store, preferences: state.preferences, reducedMotion: props.reducedMotion, touch: props.touch }}>{props.children}</Context.Provider>;
}

/** 🪝️ The site context; pages are always rendered inside its provider. */
export function useSite(): SiteContextValue {
  const value = useContext(Context);
  if (value === null) throw new Error("useSite outside SiteProvider");
  return value;
}

/** 🪝️ The folded setup and session of the store, re-rendering on every event. */
export function useSession(): { readonly setup: ReturnType<typeof useSiteState>["setup"]; readonly session: ReturnType<typeof useSiteState>["session"] } {
  const { store } = useSite();
  const state = useSiteState(store);
  return { setup: state.setup, session: state.session };
}
