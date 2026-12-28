import type { UiLabelValue } from "../../🧱️elements/📚️I18n/🟦️.tsx";

/** 🗺️ Every label of the tiled map surface: its name, keyboard help, tile status, source credits and selection announcements. */
export type UiMapLabels = {
  readonly surface: UiLabelValue;
  readonly keyboardHelp: UiLabelValue;
  readonly attribution: UiLabelValue;
  readonly attributionContributors: UiLabelValue;
  readonly attributionData: UiLabelValue;
  readonly tilesLoading: UiLabelValue;
  readonly tilesFailed: UiLabelValue;
  readonly unnamedFeatureSelected: UiLabelValue;
  readonly offline: UiLabelValue;
  readonly featureSelected: UiLabelValue;
  readonly featuresSelected: UiLabelValue;
  readonly holeName: UiLabelValue;
  readonly vertexHandle: UiLabelValue;
  readonly midpointHandle: UiLabelValue;
  readonly drawHelp: UiLabelValue;
  readonly draftVertices: UiLabelValue;
  readonly measureLength: UiLabelValue;
  readonly measureArea: UiLabelValue;
  readonly legend: UiLabelValue;
  readonly layerPositions: UiLabelValue;
  readonly layerRoutes: UiLabelValue;
  readonly layerRegions: UiLabelValue;
  readonly classRange: UiLabelValue;
  readonly classYes: UiLabelValue;
  readonly classNo: UiLabelValue;
  readonly moveLayerUp: UiLabelValue;
  readonly moveLayerDown: UiLabelValue;
  readonly scaleBar: UiLabelValue;
  readonly pointerPosition: UiLabelValue;
  readonly draftActions: UiLabelValue;
  readonly finishDraft: UiLabelValue;
  readonly undoVertex: UiLabelValue;
  readonly cancelDraft: UiLabelValue;
  readonly deleteVertex: UiLabelValue;
  readonly splitRoute: UiLabelValue;
  readonly placeSearch: UiLabelValue;
  readonly placeMatches: UiLabelValue;
  readonly noPlaceMatches: UiLabelValue;
  readonly goToCoordinates: UiLabelValue;
  readonly searchOnline: UiLabelValue;
  readonly searchOnlineNote: UiLabelValue;
  readonly searchingOnline: UiLabelValue;
  readonly cancelSearch: UiLabelValue;
  readonly onlineMatches: UiLabelValue;
  readonly noOnlineMatches: UiLabelValue;
  readonly searchOffline: UiLabelValue;
  readonly searchRateLimited: UiLabelValue;
  readonly searchTimeout: UiLabelValue;
  readonly searchUnavailable: UiLabelValue;
  readonly controls: UiLabelValue;
  readonly zoomIn: UiLabelValue;
  readonly zoomOut: UiLabelValue;
  readonly wholeWorld: UiLabelValue;
  readonly myPosition: UiLabelValue;
  readonly removeMark: UiLabelValue;
  readonly dismiss: UiLabelValue;
  readonly locating: UiLabelValue;
  readonly locationDenied: UiLabelValue;
  readonly locationUnavailable: UiLabelValue;
  readonly locationTimeout: UiLabelValue;
  readonly positionAccuracy: UiLabelValue;
  readonly markedPlace: UiLabelValue;
};

/** 🧭️ Labels of the tiled map surface (`de`). */
export const mapDe = {
  surface: { label: { normal: "Karte", beginner: "Karte" } },
  keyboardHelp: { label: { normal: "Pfeiltasten: verschieben · Plus und Minus: zoomen · N und P oder Bild ab und Bild auf: Objekt wählen · Eingabe: Objekt zentrieren · Esc: Auswahl aufheben", beginner: "Pfeiltasten: verschieben · Plus und Minus: zoomen · N und P oder Bild ab und Bild auf: Objekt wählen · Eingabe: Objekt zentrieren · Esc: Auswahl aufheben" } },
  attribution: { label: { normal: "Kartennachweis", beginner: "Kartennachweis" } },
  attributionContributors: { label: { normal: "© OpenStreetMap-Mitwirkende", beginner: "© OpenStreetMap-Mitwirkende" } },
  attributionData: { label: { normal: "Daten von OpenStreetMap", beginner: "Daten von OpenStreetMap" } },
  tilesLoading: { label: { normal: "Kartenkacheln werden geladen: {{done}} von {{total}}", beginner: "Kartenkacheln werden geladen: {{done}} von {{total}}" } },
  tilesFailed: { label: { normal: "Nicht geladene Kartenkacheln: {{count}}", beginner: "Nicht geladene Kartenkacheln: {{count}}" } },
  offline: { label: { normal: "Offline – neue Kartenkacheln können nicht geladen werden. Netzwerkverbindung prüfen.", beginner: "Offline – neue Kartenkacheln können nicht geladen werden. Netzwerkverbindung prüfen." } },
  unnamedFeatureSelected: { label: { normal: "Objekt {{position}} von {{count}} ausgewählt", beginner: "Objekt {{position}} von {{count}} ausgewählt" } },
  featureSelected: { label: { normal: "{{name}} ausgewählt, {{position}} von {{count}}", beginner: "{{name}} ausgewählt, {{position}} von {{count}}" } },
  featuresSelected: { label: { normal: "{{count}} Objekte ausgewählt", beginner: "{{count}} Objekte ausgewählt" } },
  holeName: { label: { normal: "{{name}}, Loch {{ring}}", beginner: "{{name}}, Loch {{ring}}" } },
  vertexHandle: { label: { normal: "Stützpunkt {{index}} von {{name}}", beginner: "Stützpunkt {{index}} von {{name}}" } },
  midpointHandle: { label: { normal: "Stützpunkt nach {{index}} in {{name}} einfügen", beginner: "Stützpunkt nach {{index}} in {{name}} einfügen" } },
  drawHelp: { label: { normal: "Klick oder Leertaste: Punkt setzen · Eingabe oder Doppelklick: abschließen · Rücktaste: letzten Punkt entfernen · Esc: abbrechen", beginner: "Klick oder Leertaste: Punkt setzen · Eingabe oder Doppelklick: abschließen · Rücktaste: letzten Punkt entfernen · Esc: abbrechen" } },
  draftVertices: { label: { normal: "Gesetzte Punkte: {{count}}", beginner: "Gesetzte Punkte: {{count}}" } },
  measureLength: { label: { normal: "Länge: {{value}}", beginner: "Länge: {{value}}" } },
  measureArea: { label: { normal: "Fläche: {{value}}", beginner: "Fläche: {{value}}" } },
  legend: { label: { normal: "Legende", beginner: "Legende" } },
  layerPositions: { label: { normal: "Positionen", beginner: "Positionen" } },
  layerRoutes: { label: { normal: "Routen", beginner: "Routen" } },
  layerRegions: { label: { normal: "Gebiete", beginner: "Gebiete" } },
  classRange: { label: { normal: "{{min}} bis {{max}}", beginner: "{{min}} bis {{max}}" } },
  classYes: { label: { normal: "Ja", beginner: "Ja" } },
  classNo: { label: { normal: "Nein", beginner: "Nein" } },
  moveLayerUp: { label: { normal: "Ebene {{name}} nach oben (Alt+Pfeil nach oben)", beginner: "Ebene {{name}} nach oben (Alt+Pfeil nach oben)" } },
  moveLayerDown: { label: { normal: "Ebene {{name}} nach unten (Alt+Pfeil nach unten)", beginner: "Ebene {{name}} nach unten (Alt+Pfeil nach unten)" } },
  scaleBar: { label: { normal: "Maßstab: {{value}}", beginner: "Maßstab: {{value}}" } },
  pointerPosition: { label: { normal: "Zeigerposition", beginner: "Zeigerposition" } },
  draftActions: { label: { normal: "Kartenaktionen", beginner: "Kartenaktionen" } },
  finishDraft: { label: { normal: "Abschließen", beginner: "Abschließen" } },
  undoVertex: { label: { normal: "Letzten Punkt entfernen", beginner: "Letzten Punkt entfernen" } },
  cancelDraft: { label: { normal: "Abbrechen", beginner: "Abbrechen" } },
  deleteVertex: { label: { normal: "Stützpunkt löschen", beginner: "Stützpunkt löschen" } },
  splitRoute: { label: { normal: "Route hier teilen", beginner: "Route hier teilen" } },
  placeSearch: { label: { normal: "Ort suchen", beginner: "Ort suchen" } },
  placeMatches: { label: { normal: "Treffer: {{count}}", beginner: "Treffer: {{count}}" } },
  noPlaceMatches: { label: { normal: "Kein passender Ort", beginner: "Kein passender Ort" } },
  goToCoordinates: { label: { normal: "Zu {{value}}", beginner: "Zu {{value}}" } },
  searchOnline: { label: { normal: "Online nach „{{query}}“ suchen", beginner: "Online nach „{{query}}“ suchen" } },
  searchOnlineNote: { label: { normal: "Sendet den Text und die ungefähre Kartenmitte an {{service}}", beginner: "Sendet den Text und die ungefähre Kartenmitte an {{service}}" } },
  searchingOnline: { label: { normal: "Online-Suche läuft …", beginner: "Online-Suche läuft …" } },
  cancelSearch: { label: { normal: "Suche abbrechen", beginner: "Suche abbrechen" } },
  onlineMatches: { label: { normal: "Online-Treffer: {{count}}", beginner: "Online-Treffer: {{count}}" } },
  noOnlineMatches: { label: { normal: "Online nichts gefunden", beginner: "Online nichts gefunden" } },
  searchOffline: { label: { normal: "Offline – die Online-Suche braucht eine Netzwerkverbindung.", beginner: "Offline – die Online-Suche braucht eine Netzwerkverbindung." } },
  searchRateLimited: { label: { normal: "Der Suchdienst ist ausgelastet. Bitte gleich noch einmal versuchen.", beginner: "Der Suchdienst ist ausgelastet. Bitte gleich noch einmal versuchen." } },
  searchTimeout: { label: { normal: "Der Suchdienst hat nicht rechtzeitig geantwortet.", beginner: "Der Suchdienst hat nicht rechtzeitig geantwortet." } },
  searchUnavailable: { label: { normal: "Der Suchdienst ist nicht erreichbar.", beginner: "Der Suchdienst ist nicht erreichbar." } },
  controls: { label: { normal: "Kartensteuerung", beginner: "Kartensteuerung" } },
  zoomIn: { label: { normal: "Vergrößern", beginner: "Vergrößern" } },
  zoomOut: { label: { normal: "Verkleinern", beginner: "Verkleinern" } },
  wholeWorld: { label: { normal: "Ganze Welt", beginner: "Ganze Welt" } },
  myPosition: { label: { normal: "Meine Position", beginner: "Meine Position" } },
  removeMark: { label: { normal: "Kartenmarke entfernen", beginner: "Kartenmarke entfernen" } },
  dismiss: { label: { normal: "Meldung schließen", beginner: "Meldung schließen" } },
  locating: { label: { normal: "Position wird bestimmt …", beginner: "Position wird bestimmt …" } },
  locationDenied: { label: { normal: "Der Zugriff auf den Standort wurde verweigert. In den Browsereinstellungen erlauben.", beginner: "Der Zugriff auf den Standort wurde verweigert. In den Browsereinstellungen erlauben." } },
  locationUnavailable: { label: { normal: "Der Standort ist nicht verfügbar.", beginner: "Der Standort ist nicht verfügbar." } },
  locationTimeout: { label: { normal: "Die Standortbestimmung hat zu lange gedauert.", beginner: "Die Standortbestimmung hat zu lange gedauert." } },
  positionAccuracy: { label: { normal: "Eigene Position angezeigt, genau auf {{value}}", beginner: "Eigene Position angezeigt, genau auf {{value}}" } },
  markedPlace: { label: { normal: "Markiert: {{name}}", beginner: "Markiert: {{name}}" } },
} satisfies UiMapLabels;

/** 🌍️ Labels of the tiled map surface (`en`). */
export const mapEn = {
  surface: { label: { normal: "Map", beginner: "Map" } },
  keyboardHelp: { label: { normal: "Arrow keys: pan · Plus and minus: zoom · N and P or Page Down and Page Up: select a feature · Enter: centre the feature · Esc: clear the selection", beginner: "Arrow keys: pan · Plus and minus: zoom · N and P or Page Down and Page Up: select a feature · Enter: centre the feature · Esc: clear the selection" } },
  attribution: { label: { normal: "Map attribution", beginner: "Map attribution" } },
  attributionContributors: { label: { normal: "© OpenStreetMap contributors", beginner: "© OpenStreetMap contributors" } },
  attributionData: { label: { normal: "Data from OpenStreetMap", beginner: "Data from OpenStreetMap" } },
  tilesLoading: { label: { normal: "Loading map tiles: {{done}} of {{total}}", beginner: "Loading map tiles: {{done}} of {{total}}" } },
  tilesFailed: { label: { normal: "Map tiles not loaded: {{count}}", beginner: "Map tiles not loaded: {{count}}" } },
  offline: { label: { normal: "Offline – new map tiles cannot be loaded. Check the network connection.", beginner: "Offline – new map tiles cannot be loaded. Check the network connection." } },
  unnamedFeatureSelected: { label: { normal: "Feature {{position}} of {{count}} selected", beginner: "Feature {{position}} of {{count}} selected" } },
  featureSelected: { label: { normal: "{{name}} selected, {{position}} of {{count}}", beginner: "{{name}} selected, {{position}} of {{count}}" } },
  featuresSelected: { label: { normal: "{{count}} features selected", beginner: "{{count}} features selected" } },
  holeName: { label: { normal: "{{name}}, hole {{ring}}", beginner: "{{name}}, hole {{ring}}" } },
  vertexHandle: { label: { normal: "Vertex {{index}} of {{name}}", beginner: "Vertex {{index}} of {{name}}" } },
  midpointHandle: { label: { normal: "Insert vertex after {{index}} of {{name}}", beginner: "Insert vertex after {{index}} of {{name}}" } },
  drawHelp: { label: { normal: "Click or Space: add a vertex · Enter or double click: finish · Backspace: remove the last vertex · Esc: cancel", beginner: "Click or Space: add a vertex · Enter or double click: finish · Backspace: remove the last vertex · Esc: cancel" } },
  draftVertices: { label: { normal: "Vertices placed: {{count}}", beginner: "Vertices placed: {{count}}" } },
  measureLength: { label: { normal: "Length: {{value}}", beginner: "Length: {{value}}" } },
  measureArea: { label: { normal: "Area: {{value}}", beginner: "Area: {{value}}" } },
  legend: { label: { normal: "Legend", beginner: "Legend" } },
  layerPositions: { label: { normal: "Positions", beginner: "Positions" } },
  layerRoutes: { label: { normal: "Routes", beginner: "Routes" } },
  layerRegions: { label: { normal: "Areas", beginner: "Areas" } },
  classRange: { label: { normal: "{{min}} to {{max}}", beginner: "{{min}} to {{max}}" } },
  classYes: { label: { normal: "Yes", beginner: "Yes" } },
  classNo: { label: { normal: "No", beginner: "No" } },
  moveLayerUp: { label: { normal: "Move layer {{name}} up (Alt+Up arrow)", beginner: "Move layer {{name}} up (Alt+Up arrow)" } },
  moveLayerDown: { label: { normal: "Move layer {{name}} down (Alt+Down arrow)", beginner: "Move layer {{name}} down (Alt+Down arrow)" } },
  scaleBar: { label: { normal: "Scale: {{value}}", beginner: "Scale: {{value}}" } },
  pointerPosition: { label: { normal: "Pointer position", beginner: "Pointer position" } },
  draftActions: { label: { normal: "Map actions", beginner: "Map actions" } },
  finishDraft: { label: { normal: "Finish", beginner: "Finish" } },
  undoVertex: { label: { normal: "Remove last vertex", beginner: "Remove last vertex" } },
  cancelDraft: { label: { normal: "Cancel", beginner: "Cancel" } },
  deleteVertex: { label: { normal: "Delete vertex", beginner: "Delete vertex" } },
  splitRoute: { label: { normal: "Split route here", beginner: "Split route here" } },
  placeSearch: { label: { normal: "Search places", beginner: "Search places" } },
  placeMatches: { label: { normal: "Matches: {{count}}", beginner: "Matches: {{count}}" } },
  noPlaceMatches: { label: { normal: "No matching place", beginner: "No matching place" } },
  goToCoordinates: { label: { normal: "Go to {{value}}", beginner: "Go to {{value}}" } },
  searchOnline: { label: { normal: "Search online for “{{query}}”", beginner: "Search online for “{{query}}”" } },
  searchOnlineNote: { label: { normal: "Sends the text and the rough map centre to {{service}}", beginner: "Sends the text and the rough map centre to {{service}}" } },
  searchingOnline: { label: { normal: "Searching online…", beginner: "Searching online…" } },
  cancelSearch: { label: { normal: "Cancel search", beginner: "Cancel search" } },
  onlineMatches: { label: { normal: "Online results: {{count}}", beginner: "Online results: {{count}}" } },
  noOnlineMatches: { label: { normal: "Nothing found online", beginner: "Nothing found online" } },
  searchOffline: { label: { normal: "Offline – online search needs a network connection.", beginner: "Offline – online search needs a network connection." } },
  searchRateLimited: { label: { normal: "The search service is busy. Try again in a moment.", beginner: "The search service is busy. Try again in a moment." } },
  searchTimeout: { label: { normal: "The search service did not answer in time.", beginner: "The search service did not answer in time." } },
  searchUnavailable: { label: { normal: "The search service cannot be reached.", beginner: "The search service cannot be reached." } },
  controls: { label: { normal: "Map controls", beginner: "Map controls" } },
  zoomIn: { label: { normal: "Zoom in", beginner: "Zoom in" } },
  zoomOut: { label: { normal: "Zoom out", beginner: "Zoom out" } },
  wholeWorld: { label: { normal: "Whole world", beginner: "Whole world" } },
  myPosition: { label: { normal: "My position", beginner: "My position" } },
  removeMark: { label: { normal: "Remove map mark", beginner: "Remove map mark" } },
  dismiss: { label: { normal: "Dismiss message", beginner: "Dismiss message" } },
  locating: { label: { normal: "Finding your position…", beginner: "Finding your position…" } },
  locationDenied: { label: { normal: "Location access was denied. Allow it in the browser settings.", beginner: "Location access was denied. Allow it in the browser settings." } },
  locationUnavailable: { label: { normal: "Your position is not available.", beginner: "Your position is not available." } },
  locationTimeout: { label: { normal: "Finding your position took too long.", beginner: "Finding your position took too long." } },
  positionAccuracy: { label: { normal: "Your position is shown, accurate to {{value}}", beginner: "Your position is shown, accurate to {{value}}" } },
  markedPlace: { label: { normal: "Marked: {{name}}", beginner: "Marked: {{name}}" } },
} satisfies UiMapLabels;
