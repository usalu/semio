import * as React from "react";
import { useUiTranslation } from "@semio-tech/ui-react";
import type { ComponentSceneHostProps } from "@semio-tech/framework";

/** 🚫️ Reports an unavailable graph in the language selected for this page. */
export function OmittedNodeGraphHost(_props: ComponentSceneHostProps) {
  const language = useUiTranslation().i18n.language;
  if (!language) return null;
  const primary = language.toLowerCase().split(/[-_]/u)[0];
  const text = primary === "de"
    ? "Diese Ausgabe enthält die Graph-Engine nicht. Dieser Inhalt kann hier nicht geöffnet werden."
    : primary === "en" ? "This build does not include the graph engine. This content cannot be opened here." : undefined;
  if (!text) return null;
  return React.createElement("div", { role: "status" }, text);
}
