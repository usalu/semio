import type { PlaygroundSiteV1 } from "../../../../🌐️site/📄️pages/🟦️.ts";

/** 🎯️ The local release candidate holds one requested editor. */
export function selectSiteEditorV1(site: PlaygroundSiteV1, variant: string): PlaygroundSiteV1 {
  const [editor, duplicate] = site.editors.filter(editor => editor.variant === variant);
  if (!site.staticLocalStorage || !editor || duplicate) {
    throw Error("The local site requires one declaration for the selected editor");
  }
  return { ...site, editors: [editor] };
}
