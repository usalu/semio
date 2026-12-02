import { createRoot } from "react-dom/client";
import { initUiLocaleSync } from "@semio-tech/ui-react";
import { PlayCard } from "../../../../../../../🏢️semio-tech/🎡️play/⚛️play-card.tsx";
import { PLAY_PANES } from "../../../../../../../🏢️semio-tech/🎡️play/🪧️brand.ts";
import { DemonstratorCard } from "../../../../../../../♻️mit-bestand/🧺️demonstrator/⚛️demonstrator-card.tsx";
import { demonstratorPaneViews } from "../../../../../../../♻️mit-bestand/🧺️demonstrator/🪧️brand.ts";

const locale = document.documentElement.lang === "de" ? "de" : "en";
initUiLocaleSync(locale);
const record = () => document.body.setAttribute("data-opened", "true");
createRoot(document.getElementById("cards")!).render(
  <main className="grid gap-0 sm:grid-cols-2">
    <PlayCard pane={PLAY_PANES[0]!} onClick={record} />
    <DemonstratorCard pane={demonstratorPaneViews(locale)[0]!} onClick={record} />
  </main>,
);
