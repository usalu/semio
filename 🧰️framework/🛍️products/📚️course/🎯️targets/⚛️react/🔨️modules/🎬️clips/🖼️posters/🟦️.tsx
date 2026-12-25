/** 🖼️ The posters of the clips as the application hands them down, apart from the views that show them: the application starts without those.
 * @see ../🟦️.tsx */
import { createContext, type ReactElement, type ReactNode } from "react";

/** 🖼️ The built URL of every poster the site ships, by the file name a clip names. */
export type ClipPosters = Readonly<Record<string, string>>;

/** 🪧️ The posters handed down. */
export const ClipPostersContext = createContext<ClipPosters>({});

/** 🎁️ Hands the posters of the site's build to every clip below. */
export function ClipPostersProvider(props: { readonly posters: ClipPosters | undefined; readonly children: ReactNode }): ReactElement {
  return <ClipPostersContext.Provider value={props.posters ?? {}}>{props.children}</ClipPostersContext.Provider>;
}
