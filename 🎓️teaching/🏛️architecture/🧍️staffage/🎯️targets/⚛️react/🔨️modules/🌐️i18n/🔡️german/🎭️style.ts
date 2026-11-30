/** 🎭️ Deutsche Texte der Stildimension: die Stilauswahl des Betrachters, ihre Begründungen, die Stil-Chips und der Filter. @see ../🔠️english/🎭️style.ts — Englisch, Schlüssel für Schlüssel */
import type { STYLE_EN } from "../🔠️english/🎭️style.ts";

export const STYLE_DE: Record<keyof typeof STYLE_EN, string> = {
  "style.label": "Stil",
  "style.realistic": "Realistisch",
  "style.goofy": "Goofy",
  "style.aquarell": "Aquarell",
  "style.manga": "Manga",
  "style.futuristic": "Futuristisch",
  "style.retro": "Retro",
  "style.help": "Wie Zeichnung und 3D-Modell gemacht werden. Jeder Stil ist eine handgefertigte Neuzeichnung desselben Assets auf demselben Skelett.",
  "style.summary": "{name}: {summary}",
  "style.loading": "Die Fassung im Stil {name} wird geladen",
  "style.loadingProgress": "Stilfassungen werden geladen",
  "style.failed": "Die Fassung im Stil {name} konnte nicht gelesen werden. Verbindung prüfen und erneut versuchen.",
  "style.reason.analytic": "Messansichten (thermisch, Kräfte, Momente) zeigen immer das realistische Modell; eine Zeichnungsdarstellung wählen, um einen Stil zu wählen.",
  "style.reason.none": "Von diesem Asset wurde noch keine Fassung im Stil {name} gezeichnet.",
  "style.reason.range": "Die Fassung im Stil {name} ist für 1:{min} bis 1:{max} gezeichnet, nicht für 1:{scale}.",
  "style.reason.volume": "Das 3D-Modell und die Axonometrie im Stil {name} sind für {scales} gebaut, nicht für 1:{scale}.",
  "style.reason.unknown": "Der Stil {name} gehört nicht zum Katalog.",
  "style.chips": "Stile",
  "style.chipTitle": "Gezeichnet im Stil {name}",
  "filters.styles": "Stile",
};
