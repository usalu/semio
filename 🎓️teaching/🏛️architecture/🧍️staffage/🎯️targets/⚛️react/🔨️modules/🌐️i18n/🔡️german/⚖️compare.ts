/** ⚖️ Deutsche Texte des Vergleichs. @see ../../🔠️english/⚖️compare.ts — Englisch, Schlüssel für Schlüssel */
import type { COMPARE_EN } from "../🔠️english/⚖️compare.ts";

export const COMPARE_DE: Record<keyof typeof COMPARE_EN, string> = {
  "compare.title": "Vergleichen",
  "compare.lede": "Vergleichen Sie bis zu vier Ansichten auf einer Zeitachse.",
  "compare.quick": "Schnellvergleiche",
  "compare.sameAsset": "Gleiches Asset, andere Blickrichtungen oder Darstellungen",
  "compare.threeViews": "Gleiches Asset, drei Ansichten",
  "compare.sameView": "Andere Assets, gleiche Darstellung und Blickrichtung",
  "compare.addPane": "Feld hinzufügen",
  "compare.swap": "Erste zwei tauschen",
  "compare.reset": "Zurücksetzen",
  "compare.transport": "Gemeinsame Uhr aller Felder",
  "compare.removePane": "Feld {index} entfernen",
  "compare.asset": "Asset",
  "compare.view": "Darstellung",
  "compare.pick": "Pose oder Clip",
  "compare.pickDefault": "Standard-Clip auf der gemeinsamen Uhr",
  "compare.air": "Luft und Strömung von Feld {index}",
  "compare.pose": "Pose",
  "compare.clip": "Clip",
  "compare.width": "Nennbreite",
  "compare.inspectHint": "Zeigen Sie auf ein gezeichnetes Element einer Analysedarstellung oder fokussieren Sie es, um den Wert zu lesen.",
  "compare.unknownAsset": "Dieses Asset ist nicht im Archiv",
  "compare.needTwo.title": "Zum Vergleichen braucht es zwei zeichenbare Assets",
  "compare.needTwo.body": "Derzeit lassen sich nur {count} Assets zeichnen. Noch nicht erstellte oder bei der Prüfung gescheiterte Assets lassen sich nicht vergleichen.",
  "compare.sharedClock": "Alle Felder lesen eine Uhr, daher bleiben Clips auf demselben Bild. Eine Pose bewegt sich nicht. Der Maßstab ändert Linienstärken und Detail, nie die Maße.",
};
