import { updateJobButtons, updateMarkup } from "./workspace-dom.mjs";
import { createSpectrumController, frequencyResponseCsv, binauralCorrelationCsv } from "./spectrum.mjs";
import { roomModes, modePressureSlice } from "./modes.mjs";
import { cleanMix, activeMix } from "./mix.mjs";
import {createSpecularController, specularPairAvailable, exportSpecularCsv} from "./specular.mjs";
import { createAnalysisExportController } from "./analysis-export.mjs";
import { createArrivalTransport, arrivalCsv } from "./arrivals.mjs";
import { compareReference } from "./comparison.mjs";
import { createRoomJournal } from "./room-journal.mjs";
import { newPointPosition } from "./room-domain.mjs";
import { createRoomStore, roomJournalKey } from "./room-store.mjs";
import { createCoverageController, coverageCsv } from "./coverage.mjs";
import { pathKey, preview3d } from "./preview3d.mjs";
import { MAX_POINTS, validateScene, simulate, sampleDecay, OCTAVE_BANDS } from "./engine.mjs";
import { createProject, encodeProject, MAX_PROJECT_FILE_BYTES, validProject } from "./project.mjs";
import { decodeListeningFile, encodeListeningHandoff, matchesListeningFile } from "./listening-handoff.mjs";
import { MAX_ROOM_STL_BYTES, STL_LENGTH_UNITS, decodeRoomStl, encodeRoomStl, encodeRoomStlBinary } from "./room-stl.mjs";
import { MAX_ROOM_OBJ_BYTES, decodeRoomObj, encodeRoomObj } from "./room-obj.mjs";
import { createAudioPlayer, exportImpulseResponse } from "./audio.mjs";

const words = {
  en: {
    studio: "Spatial sound studio",
    workspace: "ACOUSTIC WORKSPACE",
    title: "Hear the space before it exists.",
    subtitle: "Shape a room, place your sound, and listen to the result.",
    import: "Import project",
    export: "Export project",
    exportRoom: "Export room (.acoustic)",
    geometryTitle: "Room geometry",
    geometryImport: "Import geometry",
    geometryExport: "Export geometry",
    geometryFormat: "Geometry export format",
    geometryFormatAscii: "STL (ASCII)",
    geometryFormatBinary: "STL (binary)",
    geometryFormatObj: "Wavefront OBJ",
    geometryUnits: "Geometry units",
    geometryUpAxis: "Import up axis",
    geometryUpZ: "Z up",
    geometryUpY: "Y up",
    geometryUnitauto: "From file header (or metres)",
    geometryUnitm: "Metres (m)",
    geometryUnitcm: "Centimetres (cm)",
    geometryUnitmm: "Millimetres (mm)",
    geometryUnitft: "Feet (ft)",
    geometryUnitin: "Inches (in)",
    geometryHelpFile: "Import a closed rectangular STL or OBJ shell. Choose the file’s up axis. Exports use Z up. Auto reads the Acoustic unit marker and otherwise uses metres. Fit scales existing source and listener positions; replace creates a new room and listening pair. You can undo either import.",
    geometryImportMode: "Import behavior",
    geometryImportFit: "Fit existing setup to envelope",
    geometryImportReplace: "Replace with a new room",
    geometryInvalid: "Check the units and choose a closed rectangular shell with dimensions from 0.5 to 100 m. Use two triangles per side for STL, or triangles or quads for OBJ.",
    geometrySaved: "Room geometry imported.",
    clearAudio: "Use test signal",
    cancelWav: "Cancel WAV export",
    cancelled: "Export cancelled.",
    wavStale: "Impulse export cancelled because the audition changed.",
    invalidEdit: "Source and listening positions must be distinct and inside the room.",
    octaveMetrics: "Octave-band metrics",
    broadband: "Broadband",
    frequency: "Frequency",
    definition: "Definition D50",
    ratio: "Direct-to-reverberant ratio",
    room: "Room setup",
    dimensions: "Dimensions",
    width: "Width",
    depth: "Depth",
    height: "Height",
    surfaces: "Surface absorption",
    surface: "Surface",
    left: "Left wall",
    right: "Right wall",
    front: "Front wall",
    back: "Back wall",
    floor: "Floor",
    ceiling: "Ceiling",
    absorption: "Absorption by octave band",
    absorptionHint: "0 reflects all sound · 1 absorbs all sound",
    source: "Sound source",
    previewSource: "Source",
    listener: "Listener",
    position: "Position",
    power: "Relative power",
    heading: "Orientation",
    add: "Add",
    remove: "Remove",
    space: "SPACE PREVIEW",
    plan: "Room plan",
    planSub: "Drag the source or listener to explore the room. Press Escape to cancel a drag.",
    geometryHelp: "Empty rectangular room with specular early reflections and a diffuse late tail.",
    top: "Top view",
    paths: "Reflection paths",
    direct: "Direct",
    reflection: "First- and second-order reflections",
    volume: "Room volume",
    volumeSub: "Interior volume",
    distance: "Direct distance",
    distanceSub: "Source to listener",
    reverb: "Reverberation",
    reverbSub: "Estimated RT60 · 1 kHz",
    decay: "Reverberation by frequency",
    decaySub: "Room-wide Sabine and Eyring RT60 estimates by octave. The late tail uses Sabine and starts 80 ms after the direct arrival. EDT, T20, T30, clarity and centre time are estimates from this model.",
    listen: "Listen to your space",
    aural: "Auralization",
    ready: "Ready to play",
    playing: "Playing",
    starting: "Preparing playback",
    signal: "Source signal",
    pulse: "Impulse",
    noise: "Noise",
    speech: "Speech-shaped noise",
    file: "Use audio file",
    mode: "Listening mode",
    roomMode: "Room reflections",
    directMode: "Direct sound",
    dry: "Dry signal",
    level: "Playback level",
    wav: "Export impulse response",
    status: "Room saved on this device",
    roomSaving: "Saving room change…",
    roomConflict: "Another tab saved a room change. The latest room is shown.",
    projectImportChanged: "The room changed while opening this file. Import it again to replace the current room.",
    roomSynced: "Room updated from another tab.",
    roomStorageRecovered: "Room storage is available again.",
    privacy: "Your project stays on this device.",
    temperature: "Air temperature",
    speedOfSound: "Speed of sound",
    model: "Shoebox room · reflections up to second order",
    choose: "Choose language / Sprache wählen",
    invalid: "Could not import this project.",
    saved: "Project imported.",
    audioError: "Audio could not be played.",
    uploaded: "Audio file ready",
    noPair: "Add a source and listener to listen.",
    m: "m",
    seconds: "s",
    hz: "Hz",
    selectSource: "Selected source",
    selectListener: "Selected listener",
    reset: "Reset project",
  },
  de: {
    studio: "Raumklangstudio",
    workspace: "AKUSTIK-ARBEITSBEREICH",
    title: "Den Raum hören, bevor er entsteht.",
    subtitle: "Gestalte einen Raum, platziere Klang und höre das Ergebnis.",
    import: "Projekt importieren",
    export: "Projekt exportieren",
    exportRoom: "Raum exportieren (.acoustic)",
    geometryTitle: "Raumgeometrie",
    geometryImport: "Geometrie importieren",
    geometryExport: "Geometrie exportieren",
    geometryFormat: "Geometrie-Exportformat",
    geometryFormatAscii: "STL (ASCII)",
    geometryFormatBinary: "STL (binär)",
    geometryFormatObj: "Wavefront OBJ",
    geometryUnits: "Geometrieeinheit",
    geometryUpAxis: "Hochachse beim Import",
    geometryUpZ: "Z nach oben",
    geometryUpY: "Y nach oben",
    geometryUnitauto: "Aus Dateikopf (sonst Meter)",
    geometryUnitm: "Meter (m)",
    geometryUnitcm: "Zentimeter (cm)",
    geometryUnitmm: "Millimeter (mm)",
    geometryUnitft: "Fuß (ft)",
    geometryUnitin: "Zoll (in)",
    geometryHelpFile: "Importiere eine geschlossene rechteckige STL- oder OBJ-Hülle. Wähle die Hochachse der Datei. Beim Export zeigt die Z-Achse nach oben. Auto übernimmt die Acoustic-Einheit oder verwendet sonst Meter. Anpassen skaliert vorhandene Quellen und Hörpositionen; Ersetzen erstellt einen neuen Raum mit Quelle und Hörposition. Beide Importe sind rückgängig zu machen.",
    geometryImportMode: "Importverhalten",
    geometryImportFit: "Bestehende Einrichtung an Hülle anpassen",
    geometryImportReplace: "Durch neuen Raum ersetzen",
    geometryInvalid: "Prüfe die Einheit und wähle eine geschlossene rechteckige Hülle mit Raummaßen von 0,5 bis 100 m. Verwende für STL zwei Dreiecke pro Fläche oder für OBJ Dreiecke oder Vierecke.",
    geometrySaved: "Raumgeometrie importiert.",
    clearAudio: "Testsignal verwenden",
    cancelWav: "WAV-Export abbrechen",
    cancelled: "Export abgebrochen.",
    wavStale: "Export der Impulsantwort wegen geänderter Abhörwahl abgebrochen.",
    invalidEdit: "Quellen und Hörpositionen müssen getrennt und innerhalb des Raums liegen.",
    octaveMetrics: "Kennwerte nach Oktavband",
    broadband: "Breitband",
    frequency: "Frequenz",
    definition: "Deutlichkeit D50",
    ratio: "Direkt-zu-Nachhall-Verhältnis",
    room: "Raumeinstellungen",
    dimensions: "Abmessungen",
    width: "Breite",
    depth: "Tiefe",
    height: "Höhe",
    surfaces: "Oberflächenabsorption",
    surface: "Oberfläche",
    left: "Linke Wand",
    right: "Rechte Wand",
    front: "Vordere Wand",
    back: "Hintere Wand",
    floor: "Boden",
    ceiling: "Decke",
    absorption: "Absorption je Oktavband",
    absorptionHint: "0 reflektiert den gesamten Schall · 1 absorbiert ihn",
    source: "Schallquelle",
    previewSource: "Quelle",
    listener: "Hörposition",
    position: "Position",
    power: "Relative Leistung",
    heading: "Ausrichtung",
    add: "Hinzufügen",
    remove: "Entfernen",
    space: "RAUMVORSCHAU",
    plan: "Raumgrundriss",
    planSub: "Ziehe Quelle oder Hörposition durch den Raum. Mit Escape brichst du das Ziehen ab.",
    geometryHelp: "Leerer Quaderraum mit spiegelnden frühen Reflexionen und diffusem Nachhall.",
    top: "Draufsicht",
    paths: "Reflexionswege",
    direct: "Direkt",
    reflection: "Reflexionen erster und zweiter Ordnung",
    volume: "Raumvolumen",
    volumeSub: "Innenvolumen",
    distance: "Direktabstand",
    distanceSub: "Quelle zur Hörposition",
    reverb: "Nachhallzeit",
    reverbSub: "Geschätzte RT60 · 1 kHz",
    decay: "Nachhall nach Frequenz",
    decaySub: "Raumweite Sabine- und Eyring-RT60-Schätzungen je Oktave. Der späte Nachhall nutzt Sabine und beginnt 80 ms nach dem Direktschall. EDT, T20, T30, Klarheit und Schwerpunktzeit sind Schätzungen aus diesem Modell.",
    listen: "Höre deinen Raum",
    aural: "Auralisierung",
    ready: "Bereit zur Wiedergabe",
    playing: "Wiedergabe läuft",
    starting: "Wiedergabe wird vorbereitet",
    signal: "Quellsignal",
    pulse: "Impuls",
    noise: "Rauschen",
    speech: "Sprachähnliches Rauschen",
    file: "Audiodatei verwenden",
    mode: "Hörmodus",
    roomMode: "Raumreflexionen",
    directMode: "Direktschall",
    dry: "Trockenes Signal",
    level: "Wiedergabelautstärke",
    wav: "Impulsantwort exportieren",
    status: "Raum auf diesem Gerät gespeichert",
    roomSaving: "Raumänderung wird gespeichert …",
    roomConflict: "Ein anderer Tab hat den Raum geändert. Der neueste Stand wird angezeigt.",
    projectImportChanged: "Der Raum wurde beim Öffnen dieser Datei geändert. Importiere sie erneut, um den aktuellen Raum zu ersetzen.",
    roomSynced: "Raumänderung aus einem anderen Tab übernommen.",
    roomStorageRecovered: "Der Raumspeicher ist wieder verfügbar.",
    privacy: "Dein Projekt bleibt auf diesem Gerät.",
    temperature: "Lufttemperatur",
    speedOfSound: "Schallgeschwindigkeit",
    model: "Quaderraum · Reflexionen bis zweiter Ordnung",
    choose: "Choose language / Sprache wählen",
    invalid: "Dieses Projekt konnte nicht importiert werden.",
    saved: "Projekt importiert.",
    audioError: "Audio konnte nicht abgespielt werden.",
    uploaded: "Audiodatei bereit",
    noPair: "Füge eine Quelle und Hörposition hinzu.",
    m: "m",
    seconds: "s",
    hz: "Hz",
    selectSource: "Ausgewählte Quelle",
    selectListener: "Ausgewählte Hörposition",
    reset: "Projekt zurücksetzen",
  },
};
Object.assign(words.en, {
  analytics: "Acoustic detail",
  clarity50: "Clarity C50",
  clarity80: "Clarity C80",
  arrival: "Direct arrival",
  tail: "Diffuse tail energy",
  analyticsExport: "Export all pairs as CSV",
  arrivals: "Sound arrivals",
  arrivalsSub: "Direct and first- and second-order reflections · relative energy",
  removeSource: "Remove source",
  removeListener: "Remove listener",
});
Object.assign(words.de, {
  analytics: "Akustische Details",
  clarity50: "Klarheit C50",
  clarity80: "Klarheit C80",
  arrival: "Direkte Ankunft",
  tail: "Diffuse Nachhallenergie",
  analyticsExport: "Alle Paare als CSV exportieren",
  arrivals: "Schallankünfte",
  arrivalsSub: "Direktschall und Reflexionen erster und zweiter Ordnung · relative Energie",
  removeSource: "Quelle entfernen",
  removeListener: "Hörposition entfernen",
});
Object.assign(words.en, {
  presets: "Room presets",
  choosePreset: "Choose a starting room",
  studioPreset: "Small treated studio",
  classroomPreset: "Speech / classroom",
  hallPreset: "Reflective hall",
  materials: "Indicative material presets",
  chooseMaterial: "Choose a material",
  concrete: "Concrete",
  plaster: "Plaster",
  wood: "Wood panels",
  carpet: "Carpet",
  absorber: "Acoustic absorber",
  undo: "Undo",
  redo: "Redo",
  unsaved: "Storage unavailable · changes are in memory",
});
Object.assign(words.de, {
  presets: "Raumvorlagen",
  choosePreset: "Startraum wählen",
  studioPreset: "Kleines behandeltes Studio",
  classroomPreset: "Sprache / Klassenzimmer",
  hallPreset: "Reflektierende Halle",
  materials: "Ungefähre Materialvorlagen",
  chooseMaterial: "Material wählen",
  concrete: "Beton",
  plaster: "Putz",
  wood: "Holzplatten",
  carpet: "Teppich",
  absorber: "Akustikabsorber",
  undo: "Rückgängig",
  redo: "Wiederholen",
  unsaved: "Speicher nicht verfügbar · Änderungen nur im Arbeitsspeicher",
});
const materials = { concrete: [0.01, 0.01, 0.02, 0.02, 0.03, 0.04], plaster: [0.14, 0.1, 0.06, 0.05, 0.04, 0.03], wood: [0.28, 0.22, 0.17, 0.09, 0.1, 0.11], carpet: [0.02, 0.06, 0.14, 0.37, 0.6, 0.65], absorber: [0.25, 0.55, 0.8, 0.9, 0.9, 0.85] };
Object.assign(words.en, {
  absorptionProfile: "Absorption profile",
  profileHelp: "Choose a band to focus its coefficient. Each coefficient edit can be undone using Undo.",
  profileBand: "Edit coefficient",
  hardMaterials: "Hard surfaces",
  woodMaterials: "Wood",
  softMaterials: "Soft and absorptive",
  undoRoom: "Undo last room edit",
});
Object.assign(words.de, {
  absorptionProfile: "Absorptionsprofil",
  profileHelp: "Wähle ein Band, um seinen Koeffizienten zu bearbeiten. Jede Änderung kann mit Rückgängig widerrufen werden.",
  profileBand: "Koeffizient bearbeiten",
  hardMaterials: "Harte Oberflächen",
  woodMaterials: "Holz",
  softMaterials: "Weich und absorbierend",
  undoRoom: "Letzte Raumänderung rückgängig machen",
});
const materialGroups = [
  ["hardMaterials", ["concrete", "plaster"]],
  ["woodMaterials", ["wood"]],
  ["softMaterials", ["carpet", "absorber"]],
];
let profileBand = null;
function materialOptions() {
  return materialGroups.map(([group, items]) => '<optgroup label="' + t(group) + '">' + items.map((k) => '<option value="' + k + '">' + t(k) + "</option>").join("") + "</optgroup>").join("");
}
function absorptionProfile(values) {
  const bandLabel = (f) => (f >= 1000 ? f / 1000 + " kHz" : f + " Hz");
  const points = values.map((v, i) => [25 + i * 38, 100 - v * 80]),
    description = OCTAVE_BANDS.map((f, i) => f + " Hz: " + number(values[i], 2)).join("; ");
  return (
    '<div class="absorption-profile"><strong>' +
    t("absorptionProfile") +
    '</strong><svg viewBox="0 0 240 120" role="img" aria-label="' +
    t("absorptionProfile") +
    ": " +
    description +
    '"><path d="M25 20H215 M25 60H215 M25 100H215" stroke="#cddbd0"/><text x="2" y="24">1</text><text x="2" y="104">0</text><polyline points="' +
    points.map((p) => p.join(",")).join(" ") +
    '" fill="none" stroke="#255b4b" stroke-width="2.5"/>' +
    points
      .map(
        ([x, y], i) =>
          '<circle data-profile-point="' +
          i +
          '" cx="' +
          x +
          '" cy="' +
          y +
          '" r="' +
          (profileBand === i ? 6 : 4) +
          '" fill="' +
          (profileBand === i ? "#963e1f" : "#255b4b") +
          '"/><circle data-action="profile-band" data-band="' +
          i +
          '" cx="' +
          x +
          '" cy="' +
          y +
          '" r="12" fill="transparent" style="cursor:pointer"/>',
      )
      .join("") +
    '</svg><div class="profile-bands" role="group" aria-label="' +
    t("absorptionProfile") +
    '">' +
    OCTAVE_BANDS.map(
      (f, i) =>
        '<button type="button" class="profile-band" data-action="profile-band" data-band="' +
        i +
        '" aria-pressed="' +
        (profileBand === i) +
        '" aria-label="' +
        t("profileBand") +
        " " +
        bandLabel(f) +
        ", " +
        number(values[i], 2) +
        '">' +
        bandLabel(f) +
        "</button>",
    ).join("") +
    '</div><p class="hint">' +
    t("profileHelp") +
    '</p><button class="button" data-action="profile-undo" ' +
    (roomState.canUndo && !roomPending ? "" : "disabled") +
    ">" +
    t("undoRoom") +
    "</button></div>"
  );
}
function markProfileBand(index) {
  profileBand = index;
  document.querySelectorAll("[data-profile-point]").forEach((node) => {
    const selected = Number(node.dataset.profilePoint) === index;
    node.setAttribute("r", selected ? "6" : "4");
    node.setAttribute("fill", selected ? "#963e1f" : "#255b4b");
  });
  document.querySelectorAll('button[data-band][data-action="profile-band"]').forEach((node) => node.setAttribute("aria-pressed", String(Number(node.dataset.band) === index)));
}
const presets = { studioPreset: { size: [5, 4, 2.7], material: "absorber" }, classroomPreset: { size: [9, 7, 3], material: "plaster" }, hallPreset: { size: [20, 15, 7], material: "concrete" } };
Object.assign(words.en, { view3d: "3D view", orbitHelp: "Drag or use the arrow keys to orbit. Press + or − to zoom, or Escape to cancel a drag.", zoomIn: "Zoom in", zoomOut: "Zoom out" });
Object.assign(words.de, { view3d: "3D-Ansicht", orbitHelp: "Ziehen oder die Pfeiltasten zum Drehen verwenden. Mit + und − zoomen, mit Escape das Ziehen abbrechen.", zoomIn: "Vergrößern", zoomOut: "Verkleinern" });
let view3d = false,
  orbit = { yaw: -0.7, pitch: 0.55, zoom: 1 },
  orbitDrag = null;
Object.assign(words.en, { inspect: "Inspect a sound path", allPaths: "All paths", pathArrival: "Arrival", pathDistance: "Distance", pathEnergy: "Relative energy" });
Object.assign(words.de, { inspect: "Schallweg untersuchen", allPaths: "Alle Wege", pathArrival: "Ankunft", pathDistance: "Abstand", pathEnergy: "Relative Energie" });
let selectedPath = "";
function pathInspector(pair) {
  if (!pair) return "";
  const routes = [{ key: "direct", name: t("direct"), path: pair.direct }, ...pair.reflections.map((p) => ({ key: pathKey(p), name: p.boundaries.map(t).join(" → "), path: p }))];
  const chosen = routes.find((r) => r.key === selectedPath);
  return (
    '<label class="field"><span>' +
    t("inspect") +
    '</span><select class="control" data-select="path"><option value="">' +
    t("allPaths") +
    "</option>" +
    routes.map((r) => '<option value="' + r.key + '" ' + (r.key === selectedPath ? "selected" : "") + ">" + r.name + "</option>").join("") +
    "</select></label>" +
    (chosen ? '<p class="hint">' + t("pathArrival") + ": " + number(chosen.path.delay * 1000, 1) + " ms · " + t("pathDistance") + ": " + number(chosen.path.distance, 2) + " m · " + t("pathEnergy") + ": " + number(chosen.path.energy, 5) + "</p>" : "")
  );
}
Object.assign(words.en, {
  energyDecay: "Energy decay over time",
  decayBand: "Frequency band",
  decayHelp: "Reverse-integrated modeled energy, normalized to 0 dB at the direct arrival. EDT uses 0 to −10 dB, T20 uses −5 to −25 dB, and T30 uses −5 to −35 dB. Each interval is extrapolated to 60 dB. A dash means the range is unavailable.",
  decayUnavailable: "No modeled decay is available for this band.",
  timeAfter: "Time after direct arrival",
  modelEstimate: "Model estimates",
});
Object.assign(words.de, {
  energyDecay: "Energieabfall über die Zeit",
  decayBand: "Frequenzband",
  decayHelp:
    "Rückwärts integrierte modellierte Energie, auf 0 dB bei der direkten Ankunft normiert. EDT nutzt 0 bis −10 dB, T20 −5 bis −25 dB und T30 −5 bis −35 dB. Jedes Intervall wird auf 60 dB extrapoliert. Ein Strich bedeutet, dass der Bereich nicht verfügbar ist.",
  decayUnavailable: "Für dieses Band ist kein modellierter Abfall verfügbar.",
  timeAfter: "Zeit nach direkter Ankunft",
  modelEstimate: "Modellschätzungen",
});
Object.assign(words.en,{decayInspect:'Inspect decay at time',decayFloor:'The graph is clipped below −60 dB.',decayValueUnavailable:'Energy unavailable',decayOverlay:'Show reference decay',decayAlignment:'Each curve is aligned and normalized at its own direct arrival.',decayCurrentLegend:'Current · solid',decayReferenceLegend:'Reference · dashed'});
Object.assign(words.de,{decayInspect:'Energieabfall zum Zeitpunkt untersuchen',decayFloor:'Die Grafik ist unter −60 dB abgeschnitten.',decayValueUnavailable:'Energie nicht verfügbar',decayOverlay:'Referenzabfall anzeigen',decayAlignment:'Jede Kurve ist an ihrer eigenen direkten Ankunft ausgerichtet und normiert.',decayCurrentLegend:'Aktuell · durchgezogen',decayReferenceLegend:'Referenz · gestrichelt'});
let decayBand = "all", decayPosition=0, decayOverlay=true;
function decayDuration(pair,analysis,index){const rt=index===null?Math.max(0,...analysis.bands.map(b=>b.rt60||0)):analysis.bands[index].rt60;return Math.max(.1,Math.min(30,Math.max(rt||0,...pair.reflections.map(p=>p.delay-pair.direct.delay),.1)*1.1))}
function decayScale(pair,analysis,index){const reference=decayOverlay?comparison():null;return {reference,duration:Math.max(decayDuration(pair,analysis,index),reference?decayDuration(reference.pair,reference.analysis,index):0)}}
function decayReadout(pair,index,time,reference){const format=value=>Number.isFinite(value)?number(value,1)+' dB':t('decayValueUnavailable'),current=sampleDecay(pair,index,[time])[0];return number(time,3)+' s · '+(reference?t('currentRoom')+': '+format(current)+' · '+t('reference')+': '+format(sampleDecay(reference.pair,index,[time])[0]):format(current))}
function updateDecayPosition(position){decayPosition=Math.max(0,Math.min(1000,position));const resultValue=result(),pair=pairOf(resultValue);if(!pair)return;const index=decayBand==="all"?null:Number(decayBand),{duration,reference}=decayScale(pair,resultValue,index),label=decayReadout(pair,index,duration*decayPosition/1000,reference),slider=document.querySelector('[data-decay-position]'),cursor=document.querySelector('[data-decay-cursor]'),readout=document.querySelector('[data-decay-readout]');if(slider)slider.setAttribute('aria-valuetext',label);if(cursor){const x=55+decayPosition/1000*500;cursor.setAttribute('x1',x);cursor.setAttribute('x2',x)}if(readout)readout.textContent=label}

function decayPreview(pair, analysis) {
  if (!pair) return "";
  const index = decayBand === "all" ? null : Number(decayBand),
    metric = index === null ? pair : pair.metricsByBand[index];
  const {duration,reference}=decayScale(pair,analysis,index), readout=decayReadout(pair,index,duration*decayPosition/1000,reference);
  const times = Array.from({ length: 121 }, (_, i) => (duration * i) / 120),
    values = sampleDecay(pair, index, times),
    project = values => values.map((v, i) => (v === null ? null : [55 + (i / 120) * 500, 20 + (Math.min(60, Math.max(0, -v)) / 60) * 120])).filter(Boolean),
    points = project(values), referencePoints=reference?project(sampleDecay(reference.pair,index,times)):[];
  const control =
    '<label class="field"><span>' +
    t("decayBand") +
    '</span><select class="control" data-select="decayBand"><option value="all" ' +
    (index === null ? "selected" : "") +
    ">" +
    t("broadband") +
    "</option>" +
    OCTAVE_BANDS.map((f, i) => '<option value="' + i + '" ' + (index === i ? "selected" : "") + ">" + f + " Hz</option>").join("") +
    "</select></label>";
  const svg = (points.length||referencePoints.length)
    ? '<svg class="chart decay-time" viewBox="0 0 600 175" role="img" aria-label="' +
      t("energyDecay") +
      '"><path d="M55 20H555 M55 60H555 M55 100H555 M55 140H555" stroke="#d7e1d6"/>' +
      [0, -20, -40, -60].map((v, i) => '<text x="48" y="' + (24 + i * 40) + '" text-anchor="end" font-size="10" fill="#43574a">' + v + "</text>").join("") +
      '<polyline points="' +
      points.map((p) => p.join(",")).join(" ") +
      '" fill="none" stroke="#285e4c" stroke-width="2.5" data-decay-current/>'+(referencePoints.length?'<polyline points="'+referencePoints.map(p=>p.join(",")).join(" ")+'" fill="none" stroke="#934c28" stroke-width="2.5" stroke-dasharray="7 5" data-decay-reference/>':'')+'<line data-decay-cursor x1="'+(55+decayPosition/1000*500)+'" x2="'+(55+decayPosition/1000*500)+'" y1="20" y2="140" stroke="#933e1c" stroke-width="2"/><text x="55" y="160" fill="#43574a" font-size="10">0 s</text><text x="555" y="160" text-anchor="end" fill="#43574a" font-size="10">' +
      number(duration, 2) +
      ' s</text><text x="8" y="12" fill="#43574a" font-size="10">dB</text></svg>'
    : '<p class="hint">' + t("decayUnavailable") + "</p>";
  return (
    '<section class="card analysis-card"><div class="chart-head"><div><h3>' +
    t("energyDecay") +
    "</h3><p>" +
    t("timeAfter") +
    "</p></div></div>" +
    control +
    (referenceScene?'<label class="field"><span><input type="checkbox" data-decay-overlay '+(decayOverlay?'checked':'')+'> '+t('decayOverlay')+'</span></label>':'') +
    (reference?'<p class="hint">'+t('decayAlignment')+'</p><div class="decay-legend"><span class="decay-current-key">'+t('decayCurrentLegend')+'</span><span class="decay-reference-key">'+t('decayReferenceLegend')+'</span></div>'+(!reference.matched?'<p class="hint">'+t('comparisonFallback')+'</p>':''):'') +
    svg +
    '<p class="hint">'+t("decayFloor")+'</p><label class="field"><span>'+t("decayInspect")+' <output data-decay-readout aria-live="polite">'+readout+'</output></span><input class="range" type="range" data-decay-position data-decay-duration="'+duration+'" min="0" max="1000" step="1" value="'+decayPosition+'" aria-valuetext="'+readout+'" '+((points.length||referencePoints.length)?'':'disabled')+'></label>' +
    '<p class="hint">' +
    t("modelEstimate") +
    ": EDT " +
    number(metric?.edt) +
    " s · T20 " +
    number(metric?.t20) +
    " s · T30 " +
    number(metric?.t30) +
    ' s</p><p class="hint">' +
    t("decayHelp") +
    "</p></section>"
  );
}
Object.assign(words.en, {
  scope: "Playback scope",
  scopeSelected: "Selected source",
  scopeAll: "All sources at this listener",
  scopeHelp: "All sources play the same test signal or chosen audio in sync. Dry playback ignores source scope.",
});
Object.assign(words.de, {
  scope: "Wiedergabebereich",
  scopeSelected: "Ausgewählte Quelle",
  scopeAll: "Alle Quellen an dieser Hörposition",
  scopeHelp: "Alle Quellen spielen dasselbe Testsignal oder dieselbe Audiodatei synchron. Die trockene Wiedergabe ignoriert den Quellenbereich.",
});
Object.assign(words.en, { wavModeHelp: "WAV follows the listening mode: Room includes reflections and decay, Direct includes only direct sound, and Dry is a unity impulse at time zero with silence to 20 ms, in both channels at 48 kHz.", mixTitle: "Source mix", mute: "Mute", solo: "Solo", mixHelp: "Mute excludes a source. When any source is soloed, only unmuted solo sources play. The WAV contains the active room mix. Dry playback bypasses the mix.", mixSilent: "All sources are excluded. Room playback is silent and WAV export is unavailable.", mixSilentDry: "All sources are excluded. Dry playback and WAV export bypass the muted mix." });
Object.assign(words.de, { wavModeHelp: "Die WAV-Datei folgt dem Hörmodus: Raum enthält Reflexionen und Nachhall, Direkt nur den Direktschall und Trocken einen Einheitsimpuls bei null mit Stille bis 20 ms, in beiden Kanälen bei 48 kHz.", mixTitle: "Quellenmischung", mute: "Stumm", solo: "Solo", mixHelp: "Stumm schließt eine Quelle aus. Bei Solo spielen nur nicht stummgeschaltete Soloquellen. Die WAV-Datei enthält die aktive Raummischung. Die trockene Wiedergabe umgeht die Mischung.", mixSilent: "Alle Quellen sind ausgeschlossen. Die Raumwiedergabe ist stumm und der WAV-Export nicht verfügbar.", mixSilentDry: "Alle Quellen sind ausgeschlossen. Trockene Wiedergabe und WAV-Export umgehen die stummgeschaltete Mischung." });
Object.assign(words.en, { monitor: "Headphone monitor", monitorBroadband: "Broadband", monitorHelp: "Filters live headphone playback only. Room impulse WAV export is unchanged." });
Object.assign(words.en, { handoffExport: "Save listening handoff", handoffHelp: "The handoff saves the project and the audio file name and size, not the audio itself. Keep the audio file separately.", handoffRelink: "Select the saved audio file to resume this audition. Name and size must match; contents are not verified.", handoffMismatch: "The selected file does not match the saved name and size.", handoffCancel: "Use a test signal instead" });
Object.assign(words.de, { handoffExport: "Hörprojekt speichern", handoffHelp: "Das Hörprojekt speichert das Projekt sowie Name und Größe der Audiodatei, nicht die Audiodatei selbst. Bewahren Sie diese separat auf.", handoffRelink: "Wählen Sie die gespeicherte Audiodatei für die Wiedergabe. Name und Größe müssen übereinstimmen; der Inhalt wird nicht geprüft.", handoffMismatch: "Die gewählte Datei stimmt nicht mit dem gespeicherten Namen und der Größe überein.", handoffCancel: "Stattdessen Testsignal verwenden" });
Object.assign(words.de, { monitor: "Kopfhörer-Abhörfilter", monitorBroadband: "Breitbandig", monitorHelp: "Filtert nur die Kopfhörerwiedergabe. Der WAV-Export der Raumimpulsantwort bleibt unverändert." });
let monitorBand = "broadband";
let audioScope = "selected";
let mixes = { current: { muted: [], solo: [] }, reference: { muted: [], solo: [] } };
const mixKey = "semio-acoustic-source-mix";
function mixOrigin() { return auditionReference && referenceScene ? "reference" : "current"; }
function mixScene() { return mixOrigin() === "reference" ? referenceScene : state.scene; }
function mixIds() { return mixScene().sources.map(({ id }) => id); }
function saveMix() {
  try { viewStorage?.setItem(mixKey, JSON.stringify({ ...mixes, referenceScene: referenceScene ? JSON.stringify(referenceScene) : null })); } catch {}
}
function filteredPairs(pairs) {
  const active = new Set(activeMix(mixIds(), mixes[mixOrigin()]));
  return pairs.filter(({ sourceId }) => active.has(sourceId));
}
function mixPanel() {
  if (audioScope !== "all") return "";
  const ids = mixIds(), mix = cleanMix(mixes[mixOrigin()], ids), active = activeMix(ids, mix);
  return `<fieldset class="group"><legend>${t("mixTitle")} · ${t(mixOrigin() === "reference" ? "reference" : "currentRoom")}</legend><p class="hint">${t("mixHelp")}</p>${ids.map((id, i) => `<div class="actions"><span>${t("source")} ${i + 1}</span> ${["muted", "solo"].map((kind) => `<button type="button" class="button" data-action="mix" data-mix-key="${kind}-${i}" data-mix-kind="${kind}" data-mix-index="${i}" aria-label="${t(kind === "muted" ? "mute" : "solo")} · ${t("source")} ${i + 1}" aria-pressed="${mix[kind].includes(id)}" ${state.mode === "dry" ? "disabled" : ""}>${t(kind === "muted" ? "mute" : "solo")}</button>`).join("")}</div>`).join("")}<p class="hint" role="status">${active.length ? "" : t(state.mode === "dry" ? "mixSilentDry" : "mixSilent")}</p></fieldset>`;
}
function audioPairs(r) {
  const selected = pairOf(r);
  return audioScope === "all" && selected ? filteredPairs(r.pairs.filter((p) => p.receiverId === selected.receiverId)) : selected;
}
Object.assign(words.en, {
  coverage: "Room coverage",
  coverageHelp: "Selected source · grid cells at listening height. Direct level is relative to a unit-power source at 1 m. DRR and C50 are broadband modeled estimates.",
  coverageHeight: "Listening height (m)",
  coverageMetric: "Metric",
  directLevel: "Direct level (dB)",
  coverageDrr: "Direct-to-reverberant ratio (dB)",
  coverageC50: "Clarity C50 (dB)",
  coverageRun: "Calculate coverage",
  coverageCancel: "Cancel calculation",
  coverageWaiting: "Choose a height and calculate coverage.",
  coverageProgress: "Rows calculated",
  coverageDone: "Coverage complete",
  coverageCancelled: "Calculation cancelled",
  coverageError: "Coverage calculation unavailable",
  coverageRange: "Range",
  coverageCell: "Selected cell",
  coverageKeys: "Use the arrow keys to inspect cells. Low y is at the bottom.",
  coverageMissing: "Unavailable",
});
Object.assign(words.de, {
  coverage: "Raumabdeckung",
  coverageHelp: "Ausgewählte Quelle · Rasterzellen auf Hörhöhe. Direktschallpegel relativ zu einer Quelle mit Einheitsleistung in 1 m Abstand. DRR und C50 sind breitbandige Modellschätzungen.",
  coverageHeight: "Hörhöhe (m)",
  coverageMetric: "Messgröße",
  directLevel: "Direktschallpegel (dB)",
  coverageDrr: "Direkt-Nachhall-Verhältnis (dB)",
  coverageC50: "Klarheit C50 (dB)",
  coverageRun: "Abdeckung berechnen",
  coverageCancel: "Berechnung abbrechen",
  coverageWaiting: "Höhe wählen und Abdeckung berechnen.",
  coverageProgress: "Berechnete Zeilen",
  coverageDone: "Abdeckung berechnet",
  coverageCancelled: "Berechnung abgebrochen",
  coverageError: "Abdeckungsberechnung nicht verfügbar",
  coverageRange: "Bereich",
  coverageCell: "Ausgewählte Zelle",
  coverageKeys: "Mit den Pfeiltasten Zellen untersuchen. Niedrige y-Werte liegen unten.",
  coverageMissing: "Nicht verfügbar",
});
let coverageHeight = 1.5,
  coverageMetric = "relativeDirectLevel",
  coverageResolution = 12,
  coverageCell = 0;
const coverage = createCoverageController({ onUpdate: () => updateCoverage() });
Object.assign(words.en, { analyticsJson: "Export analysis JSON", analyticsCancel: "Cancel export", analyticsProgress: "Exporting source/listener pairs", analyticsDone: "Analysis ready", analyticsStale: "Room changed. Export the analysis again.", analyticsDownload: "Download prepared CSV", analyticsJsonDownload: "Download prepared JSON", analyticsCancelled: "Analysis export cancelled", analyticsError: "Analysis export failed" });
Object.assign(words.de, { analyticsJson: "Analyse als JSON exportieren", analyticsCancel: "Export abbrechen", analyticsProgress: "Quell- und Hörpositionspaare werden exportiert", analyticsDone: "Analyse bereit", analyticsStale: "Raum geändert. Exportieren Sie die Analyse erneut.", analyticsDownload: "Vorbereitete CSV herunterladen", analyticsJsonDownload: "Vorbereitetes JSON herunterladen", analyticsCancelled: "Analyseexport abgebrochen", analyticsError: "Analyseexport fehlgeschlagen" });
const analysisExport = createAnalysisExportController({ onUpdate: value => {
  updateAnalysisExport();
  if (value.status === "done") downloadAnalysisReport(value);
} });
function downloadAnalysisReport(value) {
  if (roomEditPending()) return;
  analysisExport.syncScene(roomState.scene);
  if (analysisExport.current !== value) return;
  const type = value.format === "json" ? "application/json" : "text/csv;charset=utf-8";
  download("semio-acoustic-analysis." + value.format, new Blob([value.text], { type }));
}
function analysisDownloadText(value) {
  return t(value?.format === "json" ? "analyticsJsonDownload" : "analyticsDownload");
}
function analysisExportStatus(value) {
  if (!value) return "";
  if (value.status === "running") return t("analyticsProgress") + ": " + value.done + " / " + value.total;
  return t({ done: "analyticsDone", cancelled: "analyticsCancelled", stale: "analyticsStale", error: "analyticsError" }[value.status]);
}
function updateAnalysisExport() {
  const value = analysisExport.current, running = value?.status === "running";
  const csv = document.querySelector('[data-action="csv"]'), json = document.querySelector('[data-action="analysis-json"]');
  const start = value?.format === "json" ? json : csv;
  const cancel = document.querySelector('[data-action="csv-cancel"]'), status = document.querySelector('[data-analysis-export-status]');
  const save = document.querySelector('[data-action="csv-download"]');
  const active = document.activeElement;
  const moveFocus = running ? active === start : active === cancel || (active === save && value?.status !== "done");
  if (csv) csv.disabled = running || roomEditPending();
  if (json) json.disabled = running || roomEditPending();
  if (cancel) cancel.disabled = !running;
  if (save) {
    save.hidden = value?.status !== "done";
    save.disabled = roomEditPending();
    save.textContent = analysisDownloadText(value);
  }
  if (moveFocus) (running ? cancel : start)?.focus();
  if (status) status.textContent = analysisExportStatus(value);
}
function coverageKey() {
  return JSON.stringify([state.scene.room, selected().source, { height: coverageHeight, columns: coverageResolution, rows: coverageResolution }]);
}
Object.assign(words.en, { coverageResolution: "Grid resolution", coverageReceiver: "Use listener height", coverageExport: "Download coverage CSV" });
Object.assign(words.de, { coverageResolution: "Rasterauflösung", coverageReceiver: "Hörhöhe übernehmen", coverageExport: "Abdeckung als CSV herunterladen" });
Object.assign(words.en,{specularTitle:'Higher-order specular analysis',specularHelp:'This estimate assumes specular reflections up to the chosen order. Headphone playback uses the hybrid room model.',specularOrder:'Maximum reflection order',specularStart:'Calculate specular analysis',specularCancel:'Cancel analysis',specularReady:'Choose an order and calculate for the selected pair.',specularInterior:'Source and listener must be strictly inside the room.',specularProgress:'Paths processed',specularComplete:'Analysis complete',specularCancelled:'Analysis cancelled',specularError:'Analysis could not be completed.',specularPaths:'Paths',specularBands:'Specular results by octave',specularCsv:'Download specular CSV'});
Object.assign(words.de,{specularTitle:'Spiegelnde Analyse höherer Ordnung',specularHelp:'Diese Schätzung nutzt Spiegelquellen bis zur gewählten Ordnung. Die Kopfhörervorschau nutzt das hybride Raummodell.',specularOrder:'Maximale Reflexionsordnung',specularStart:'Spiegelnde Analyse berechnen',specularCancel:'Analyse abbrechen',specularReady:'Ordnung wählen und das ausgewählte Paar berechnen.',specularInterior:'Quelle und Hörposition müssen vollständig innerhalb des Raums liegen.',specularProgress:'Berechnete Schallwege',specularComplete:'Analyse abgeschlossen',specularCancelled:'Analyse abgebrochen',specularError:'Die Analyse konnte nicht abgeschlossen werden.',specularPaths:'Schallwege',specularBands:'Spiegelnde Ergebnisse je Oktave',specularCsv:'Spiegelnde Analyse als CSV herunterladen'});
let specularOrder=24,specularRunKey=null;
const specular=createSpecularController({onUpdate:()=>updateSpecular()});
function specularKey() {
  const { source, receiver } = selected();
  return JSON.stringify([state.scene.room, source, receiver?.id, receiver?.position, specularOrder]);
}
function specularAvailable(){const {source,receiver}=selected();return !!source&&!!receiver&&specularPairAvailable(state.scene,source.id,receiver.id)}
function specularPanel(){return '<section class="card analysis-card"><div class="chart-head"><div><h3>'+t('specularTitle')+'</h3><p>'+t('specularHelp')+'</p></div></div><div class="specular-controls"><label class="field"><span>'+t('specularOrder')+'</span><input class="control" data-specular-order type="number" min="2" max="40" step="1" value="'+specularOrder+'"></label><button class="button" data-action="specular-start" '+(roomEditPending()||!specularAvailable()||specular.value()?.status==='running'?'disabled':'')+'>'+t('specularStart')+'</button><button class="button" data-action="specular-cancel" '+(specular.value()?.status==='running'?'':'disabled')+'>'+t('specularCancel')+'</button><button class="button" data-action="specular-csv" '+(!roomEditPending()&&specular.value()?.status==='complete'&&specularRunKey===specularKey()?'':'disabled')+'>'+t('specularCsv')+'</button></div><div id="specular-result" data-managed-content></div></section>'}
function updateSpecular(){
  const target=document.querySelector('#specular-result');if(!target)return;
  const value=specular.value(),running=value?.status==='running',available=specularAvailable();
  const start=document.querySelector('[data-action="specular-start"]'),cancel=document.querySelector('[data-action="specular-cancel"]'),downloadButton=document.querySelector('[data-action="specular-csv"]');
  updateJobButtons(start, cancel, available && !running && !roomEditPending(), running);
  if (downloadButton) downloadButton.disabled = roomEditPending() || !(available && value?.status === 'complete' && specularRunKey === specularKey());
  if (!available || !value) {
    updateMarkup(target, '<p class="hint" role="status">'+t(available ? 'specularReady' : 'specularInterior')+'</p>');
    return;
  }
  const status=running?t('specularProgress')+': '+value.completed+' / '+value.total:value.status==='complete'?t('specularComplete'):value.status==='cancelled'?t('specularCancelled'):t('specularError');
  let content='<p class="hint" role="status">'+status+'</p>';
  if(running)content+='<progress aria-label="'+t('specularProgress')+'" value="'+value.completed+'" max="'+value.total+'"></progress>';
  if(value.status==='complete'&&value.result){
    const result=value.result,columns=['C50 (dB)','C80 (dB)','D50 (%)','DRR (dB)','Ts (ms)'];
    const cells=row=>[number(row.clarity50,1),number(row.clarity80,1),number(Number.isFinite(row.definition50)?row.definition50*100:null,1),number(row.directToReverberant,1),number(centreTimeMs(row.centreTime),1)];
    const rows=[[''+t('broadband'),result.broadband],...result.bands.map(b=>[b.frequency+' Hz',b])];
    content+='<p class="hint">'+t('specularPaths')+': '+result.pathCount+'</p><div class="band-table" tabindex="0" role="region" aria-label="'+t('specularBands')+'"><table><thead><tr><th scope="col">'+t('frequency')+'</th>'+columns.map(c=>'<th scope="col">'+c+'</th>').join('')+'</tr></thead><tbody>'+rows.map(([label,row])=>'<tr><th scope="row">'+label+'</th>'+cells(row).map(c=>'<td>'+c+'</td>').join('')+'</tr>').join('')+'</tbody></table></div>';
  }
  updateMarkup(target, content);
}
function coveragePanel() {
  return (
    '<section class="card analysis-card"><div class="chart-head"><div><h3>' +
    t("coverage") +
    "</h3><p>" +
    t("coverageHelp") +
    '</p></div></div><div class="coverage-controls"><label class="field"><span>' +
    t("coverageHeight") +
    '</span><input class="control" data-coverage-height type="number" min="0" max="' +
    state.scene.room.height +
    '" step="any" value="' +
    coverageHeight +
    '"></label><button class="button" data-action="coverage-receiver">' +
    t("coverageReceiver") +
    '</button><label class="field"><span>' +
    t("coverageResolution") +
    '</span><select class="control" data-select="coverageResolution">' +
    [8, 12, 20, 32].map((n) => '<option value="' + n + '" ' + (n === coverageResolution ? "selected" : "") + ">" + n + " × " + n + "</option>").join("") +
    '</select></label><label class="field"><span>' +
    t("coverageMetric") +
    '</span><select class="control" data-select="coverageMetric">' +
    [
      ["relativeDirectLevel", "directLevel"],
      ["directToReverberant", "coverageDrr"],
      ["clarity50", "coverageC50"],
    ]
      .map(([v, k]) => '<option value="' + v + '" ' + (coverageMetric === v ? "selected" : "") + ">" + t(k) + "</option>")
      .join("") +
    '</select></label><button class="button" data-action="coverage-run" ' + (roomEditPending() ? 'disabled' : '') + '>' +
    t("coverageRun") +
    '</button><button class="button" data-action="coverage-cancel" ' +
    (coverage.current?.status === "running" ? "" : "disabled") +
    ">" +
    t("coverageCancel") +
    '</button><button class="button" data-action="coverage-export" ' +
    (!roomEditPending() && coverage.current?.status === "done" && coverage.current.key === coverageKey() ? "" : "disabled") +
    ">" +
    t("coverageExport") +
    '</button></div><p class="hint" role="status" data-coverage-status></p><div id="coverage-result" data-managed-content></div></section>'
  );
}
let coverageView;
function mountCoverage(target, result) {
  const { columns, rows } = result.grid;
  let cells = "";
  for (let row = rows - 1; row >= 0; row--) {
    for (let column = 0; column < columns; column++) {
      const index = row * columns + column;
      cells += '<span aria-hidden="true" data-coverage-cell="' + index + '" class="coverage-cell"></span>';
    }
  }
  target.innerHTML =
    '<p class="hint">' +
    t("coverageKeys") +
    '</p><div class="coverage-grid" role="group" tabindex="0" data-coverage-grid aria-label="' +
    t("coverage") +
    '" aria-describedby="coverage-cell-description" style="grid-template-columns:repeat(' +
    columns +
    ',1fr)">' +
    cells +
    '</div><p class="hint" data-coverage-range></p><p class="hint" id="coverage-cell-description" aria-live="polite"></p>';
  const items = [];
  for (const cell of target.querySelectorAll("[data-coverage-cell]")) items[Number(cell.dataset.coverageCell)] = cell;
  return {
    key: result.key, target, language, items, colors: [], selected: undefined,
    range: target.querySelector("[data-coverage-range]"),
    description: target.querySelector("#coverage-cell-description"),
  };
}
function updateCoverage() {
  const target = document.querySelector("#coverage-result");
  if (!target) return;
  const result = coverage.current;
  const current = result?.key === coverageKey();
  const exportButton = document.querySelector('[data-action="coverage-export"]');
  const cancel = document.querySelector('[data-action="coverage-cancel"]');
  if (exportButton) exportButton.disabled = roomEditPending() || !(current && result.status === "done");
  const start = document.querySelector('[data-action="coverage-run"]');
  const announcement = document.querySelector("[data-coverage-status]");
  updateJobButtons(start, cancel, !roomEditPending(), current && result.status === "running");
  if (!current) {
    if (coverageView?.target !== target || coverageView.key !== undefined || coverageView.language !== language) {
      target.replaceChildren();
      coverageView = { target, language };
    }
    if (announcement && announcement.textContent !== t("coverageWaiting")) announcement.textContent = t("coverageWaiting");
    return;
  }
  if (coverageView?.target !== target || coverageView.key !== result.key || coverageView.language !== language) coverageView = mountCoverage(target, result);
  const view = coverageView;
  const count = result.rows.filter(Boolean).length;
  const values = result.rows.flatMap(row => (row ?? []).map(cell => cell[coverageMetric])).filter(Number.isFinite);
  const min = values.length ? Math.min(...values) : 0;
  const max = values.length ? Math.max(...values) : 0;
  const status = result.status === "running" ? t("coverageProgress") + ": " + count + " / " + result.grid.rows : result.status === "done" ? t("coverageDone") : result.status === "cancelled" ? t("coverageCancelled") : t("coverageError");
  const { columns } = result.grid;
  for (const [index, cell] of view.items.entries()) {
    const value = result.rows[Math.floor(index / columns)]?.[index % columns]?.[coverageMetric];
    const color = Number.isFinite(value)
      ? "hsl(" + (max === min ? 125 : 210 - 170 * (value - min) / (max - min)) + " 50% 53%)"
      : "#e7ebe4";
    if (color !== view.colors[index]) {
      cell.style.backgroundColor = color;
      view.colors[index] = color;
    }
  }
  if (view.selected !== coverageCell) {
    view.items[view.selected]?.classList.remove("chosen");
    view.items[coverageCell]?.classList.add("chosen");
    view.selected = coverageCell;
  }
  const cell = result.rows[Math.floor(coverageCell / columns)]?.[coverageCell % columns];
  const value = cell?.[coverageMetric];
  const summary = t("coverageCell") + ": " + (cell ? "x " + number(cell.x, 2) + " m, y " + number(cell.y, 2) + " m, " + (Number.isFinite(value) ? number(value, 1) + " dB" : t("coverageMissing")) : t("coverageMissing"));
  const range = t("coverageRange") + ": " + (values.length ? number(min, 1) + " – " + number(max, 1) + " dB" : t("coverageMissing"));
  for (const [node, text] of [[announcement, status], [view.range, range], [view.description, summary]]) {
    if (node && node.textContent !== text) node.textContent = text;
  }
}
const viewKey = "semio-acoustic-room-view";
function browserStorage(name) {
  try {
    return globalThis[name];
  } catch {
    return undefined;
  }
}
const viewStorage = browserStorage("sessionStorage");
let state = createProject();
const journal = createRoomJournal(state.scene, {
  store: createRoomStore(browserStorage("indexedDB")),
  onRecovery: notifyRoom,
});
const roomNotificationKey = roomJournalKey + "-updated";
const roomUpdates = typeof window !== "undefined" && typeof globalThis.BroadcastChannel === "function"
  ? new BroadcastChannel(roomNotificationKey)
  : undefined;
let roomState = journal.read(),
  roomPending = false,
  roomSyncQueued = false,
  roomNotice = "",
  buffer,
  audioFileName,
  audioReference,
  pendingAudioReference,
  clipOffset = 0,
  clipLoop = false,
  clipClock,
  audioLoad = 0,
  projectLoad = 0,
  geometryUnit = "auto",
  geometryUpAxis = "z",
  geometryImportMode = "replace",
  geometryFormat = "ascii",
  geometrySelection,
  projectSelectionRevision,
  projectCommit = Promise.resolve(),
  playRevision = 0,
  preparingAudio = false,
  wavExport,
  message = "",
  player = createAudioPlayer({ onEnded: () => {
    if (buffer) {clipOffset = buffer.duration;syncClipPlayback()}
    else render();
  } });
Object.assign(words.en, { clipPause: "Pause", clipStop: "Stop audio", clipLoop: "Loop audio", clipPosition: "Playback position" });
Object.assign(words.de, { clipPause: "Pausieren", clipStop: "Audio stoppen", clipLoop: "Audio wiederholen", clipPosition: "Wiedergabeposition" });

function haltAudition() {
  playRevision += 1;
  preparingAudio = false;
  player.stop();
}

function clipTime(value) {
  return number(value, 1) + " s / " + number(buffer.duration, 1) + " s";
}

function clipControls() {
  if (!buffer) return "";
  const position = player.position() ?? clipOffset;
  return `<div class="group"><label class="field"><span>${t("clipPosition")}</span><input class="range" type="range" min="0" max="${buffer.duration}" step="0.1" value="${position}" aria-valuetext="${clipTime(position)}" data-clip-position></label><span class="hint" data-clip-time aria-hidden="true">${clipTime(position)}</span><label class="field"><span>${t("clipLoop")}</span><input type="checkbox" data-clip-loop ${clipLoop ? "checked" : ""}></label><button class="button" data-action="clip-stop" ${player.playing || clipOffset ? "" : "disabled"}>${t("clipStop")}</button></div>`;
}

function setClipTime(input, position) {
  const text = clipTime(position);
  input.setAttribute("aria-valuetext", text);
  const time = document.querySelector("[data-clip-time]");
  if (time) time.textContent = text;
}

function refreshClipClock() {
  clearTimeout(clipClock);
  if (!buffer || !player.playing) return;
  const input = document.querySelector("[data-clip-position]");
  if (input && !input.matches(":active")) {
    const position = player.position() ?? clipOffset;
    input.value = position;
    setClipTime(input, position);
  }
  clipClock = setTimeout(refreshClipClock, 125);
}

function syncClipPlayback() {
  const button=document.querySelector('[data-action="play"]'),status=document.querySelector('[data-player-status]'),stop=document.querySelector('[data-action="clip-stop"]'),input=document.querySelector('[data-clip-position]'),notice=document.querySelector('[data-audio-status]');
  if(button){button.setAttribute('aria-label',player.playing?t('clipPause'):(language==='de'?'Abspielen':'Play'));button.textContent=player.playing?'Ⅱ':'▶'}
  if(status)status.textContent=player.playing?t(preparingAudio?'starting':'playing'):t('ready');
  if(stop)stop.disabled=!(player.playing||clipOffset);
  if(input&&!input.matches(':active')){const position=player.position()??clipOffset;input.value=position;setClipTime(input,position)}
  if(notice)notice.textContent=message;
  refreshClipClock();
}

async function startAudition(offset = 0, {preserveControls = false} = {}) {
  arrivalsTransport.pause();
  const request = ++playRevision;
  const analysis = result();
  if (!pairOf(analysis)) {
    message = t("noPair");
    if(preserveControls)syncClipPlayback();else render();
    return;
  }
  preparingAudio = true;
  message = "";
  try {
    const auditioned = audition(analysis);
    const playback = player.play(auditioned.pairs, auditioned.analysis.bands, {
      signal: state.signal, buffer, heading: (auditioned.pair.receiverHeading * Math.PI) / 180,
      mode: state.mode, volume: state.volume, offset, loop: !buffer || clipLoop,
    });
    if(preserveControls)syncClipPlayback();else render();
    await playback;
  } catch {
    if (request === playRevision) message = t("audioError");
  } finally {
    if (request === playRevision) {
      preparingAudio = false;
      if(preserveControls)syncClipPlayback();else render();
    }
  }
}

Object.assign(words.en, {
  compare: "Room A/B comparison",
  captureReference: "Capture current as reference",
  clearReference: "Remove reference",
  reference: "Reference",
  currentRoom: "Current room",
  difference: "Change",
  listenCurrent: "Listen to current",
  listenReference: "Listen to reference",
  noReference: "Capture the current room to compare it with later edits.",
  comparisonHelp: "Reference stays on this device. Analytics compare the selected source and listener; dry playback is identical.",
  comparisonFallback: "Selected source or listener is absent from the reference; its first available counterpart is used.",
  referenceMemory: "Reference saved in memory only; device storage is unavailable.",
  referenceSaved: "Reference saved on this device.",
  referenceClearError: "Reference was removed from memory, but device storage could not be cleared.",
});
Object.assign(words.de, {
  compare: "Raumvergleich A/B",
  captureReference: "Aktuellen Raum als Referenz speichern",
  clearReference: "Referenz entfernen",
  reference: "Referenz",
  currentRoom: "Aktueller Raum",
  difference: "Änderung",
  listenCurrent: "Aktuellen Raum hören",
  listenReference: "Referenz hören",
  noReference: "Speichere den aktuellen Raum, um spätere Änderungen zu vergleichen.",
  comparisonHelp: "Die Referenz bleibt auf diesem Gerät. Die Analyse vergleicht ausgewählte Quelle und Hörposition; trockenes Audio ist identisch.",
  comparisonFallback: "Die ausgewählte Quelle oder Hörposition fehlt in der Referenz; das erste verfügbare Gegenstück wird verwendet.",
  referenceMemory: "Referenz nur im Arbeitsspeicher; Gerätespeicher nicht verfügbar.",
  referenceSaved: "Referenz auf diesem Gerät gespeichert.",
  referenceClearError: "Referenz aus dem Arbeitsspeicher entfernt; der Gerätespeicher konnte nicht gelöscht werden.",
});
Object.assign(words.en,{referenceUndo:'Undo reference change',referenceRestored:'Previous reference restored.',referenceConflict:'The reference changed in another tab; recovery was not applied.'});
Object.assign(words.de,{referenceUndo:'Referenzänderung rückgängig machen',referenceRestored:'Vorherige Referenz wiederhergestellt.',referenceConflict:'Die Referenz wurde in einem anderen Tab geändert; die Wiederherstellung wurde nicht angewendet.'});
const referenceKey="semio-acoustic-reference",referenceUndoKey="semio-acoustic-reference-undo";
let referenceUndo=null;
function saveReferenceUndo(value){referenceUndo=value;try{viewStorage?.removeItem(referenceUndoKey);if(value?.persisted)viewStorage?.setItem(referenceUndoKey,JSON.stringify(value))}catch{}}
function writeReference(scene){try{const storage=browserStorage("localStorage");if(!storage)throw Error();if(scene)storage.setItem(referenceKey,JSON.stringify(scene));else storage.removeItem(referenceKey);return true}catch{return false}}
function changeReference(next){
  const before=referenceScene?structuredClone(referenceScene):null,restoreAudition=next===null&&auditionReference;
  referenceScene=next?structuredClone(next):null;comparisonCache=null;
  mixes.reference={muted:[],solo:[]};saveMix();
  if(!referenceScene)auditionReference=false;
  const persisted=writeReference(referenceScene);
  saveReferenceUndo({before,expected:referenceScene?JSON.stringify(referenceScene):null,restoreAudition,persisted});
  referenceNotice=persisted?(referenceScene?t("referenceSaved"):""):(referenceScene?t("referenceMemory"):t("referenceClearError"));
  updateAudio(result(), true);render();
}
function undoReference(){
  const undo=referenceUndo;if(!undo)return;
  const returnFocus=document.activeElement?.matches?.('[data-action="reference-undo"]');
  if(undo.persisted){try{const storage=browserStorage("localStorage");if(storage&&storage.getItem(referenceKey)!==undo.expected){referenceNotice=t("referenceConflict");render();return}}catch{}}
  referenceScene=undo.before?structuredClone(undo.before):null;comparisonCache=null;
  mixes.reference={muted:[],solo:[]};saveMix();
  auditionReference=!!referenceScene&&(auditionReference||undo.restoreAudition);
  const persisted=writeReference(referenceScene);saveReferenceUndo(null);
  referenceNotice=persisted?t("referenceRestored"):(referenceScene?t("referenceMemory"):t("referenceClearError"));
  updateAudio(result(), true);render();
  if(returnFocus)document.querySelector('[data-action="reference-capture"]')?.focus();
}
let referenceScene = null,
  auditionReference = false,
  referenceNotice = "",
  comparisonCache;
function comparison() {
  if (!referenceScene) return null;
  const { source, receiver } = selected(),
    key = JSON.stringify([state.scene, referenceScene, source.id, receiver.id]);
  if (comparisonCache?.key === key) return comparisonCache.value;
  try {
    const value = compareReference(state.scene, referenceScene, source.id, receiver.id);
    comparisonCache = { key, value };
    return value;
  } catch {
    return null;
  }
}
function comparisonPanel() {
  const data = comparison(),
    rows = [
      ["reverb", "rt60", "s"],
      ["distance", "distance", "m"],
      ["clarity50", "clarity50", "dB"],
      ["clarity80", "clarity80", "dB"],
      ["DRR", "drr", "dB"],
      ["definition", "definition50", "%"],
    ];
  const table = data
    ? '<div class="band-table"><table><thead><tr><th scope="col"></th><th scope="col">' +
      t("reference") +
      '</th><th scope="col">' +
      t("currentRoom") +
      '</th><th scope="col">' +
      t("difference") +
      "</th></tr></thead><tbody>" +
      rows
        .map(([label, key, unit]) => {
          const a = data.baseline[key],
            b = data.current[key];
          return '<tr><th scope="row">' + t(label) + (key === "rt60" ? " · 1 kHz" : "") + " (" + unit + ")</th><td>" + number(a) + "</td><td>" + number(b) + "</td><td>" + number(Number.isFinite(a) && Number.isFinite(b) ? b - a : null) + "</td></tr>";
        })
        .join("") +
      "</tbody></table></div>"
    : '<p class="hint">' + t("noReference") + "</p>";
  return (
    '<section class="card analysis-card"><div class="chart-head"><div><h3>' +
    t("compare") +
    "</h3><p>" +
    t("comparisonHelp") +
    '</p></div></div><div class="actions"><button class="button" data-action="reference-capture" ' + (roomEditPending() ? 'disabled' : '') + '>' +
    t("captureReference") +
    '</button><button class="button" data-action="reference-clear" ' +
    (data ? "" : "disabled") +
    ">" +
    t("clearReference") +
    '</button><button class="button" data-action="reference-undo" ' +
    (referenceUndo ? "" : "disabled") +
    ">" + t("referenceUndo") +
    '</button></div><div class="actions"><button class="button" data-action="audition-current" aria-pressed="' +
    !auditionReference +
    '">' +
    t("listenCurrent") +
    '</button><button class="button" data-action="audition-reference" aria-pressed="' +
    auditionReference +
    '" ' +
    (data ? "" : "disabled") +
    ">" +
    t("listenReference") +
    '</button></div><p class="hint" role="status">' +
    escapeHtml([referenceNotice, data && !data.matched ? t("comparisonFallback") : ""].filter(Boolean).join(" ")) +
    "</p>" +
    table +
    "</section>"
  );
}

state.scene = roomState.scene;
try {
  const savedReference = JSON.parse(browserStorage("localStorage")?.getItem("semio-acoustic-reference") || "null");
  if (savedReference && !validateScene(savedReference).length) referenceScene = savedReference;
} catch {}
try {
  const savedUndo=JSON.parse(viewStorage?.getItem(referenceUndoKey)||"null");
  const validSnapshot=value=>value===null||(value&&validateScene(value).length===0);
  if(savedUndo&&savedUndo.persisted===true&&typeof savedUndo.restoreAudition==="boolean"&&validSnapshot(savedUndo.before)&&savedUndo.expected===(referenceScene?JSON.stringify(referenceScene):null))referenceUndo=savedUndo;
} catch {}

try {
  const saved = JSON.parse(viewStorage?.getItem(mixKey) || "null");
  mixes.current = cleanMix(saved?.current, state.scene.sources.map(({id}) => id));
  if (saved?.referenceScene === (referenceScene ? JSON.stringify(referenceScene) : null)) mixes.reference = cleanMix(saved?.reference, referenceScene?.sources.map(({id}) => id) ?? []);
} catch {}
try {
  const view = JSON.parse(viewStorage?.getItem(viewKey) ?? "null");
  const { coverage: _coveragePrefs, ...viewState } = view ?? {};
  const project = { ...viewState, scene: roomState.scene };
  if (validProject(project)) state = project;
  if (Number.isFinite(view?.coverage?.height) && view.coverage.height >= 0) coverageHeight = Math.min(view.coverage.height, state.scene.room.height);
  if ([8, 12, 20, 32].includes(view?.coverage?.resolution)) coverageResolution = view.coverage.resolution;
  if (["relativeDirectLevel", "directToReverberant", "clarity50"].includes(view?.coverage?.metric)) coverageMetric = view.coverage.metric;
} catch {}
const supportedLanguage = (value) => typeof value === "string" && Object.hasOwn(words, value);
const browserLanguage = (navigator.languages || [navigator.language])
  .map((tag) => tag?.split("-")[0].toLowerCase())
  .find(supportedLanguage);
let language = browserLanguage ?? null;
try {
  const preferredLanguage = localStorage.getItem("semio-acoustic-language");
  if (supportedLanguage(preferredLanguage)) language = preferredLanguage;
} catch {}
const t = (k) => words[language]?.[k] || k;
const escapeHtml = (x) => String(x).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const numberFormats = new Map();
function number(value, digits = 2) {
  if (!Number.isFinite(value)) return "—";
  const key = language + digits;
  if (!numberFormats.has(key)) {
    numberFormats.set(key, new Intl.NumberFormat(language, { minimumFractionDigits: digits, maximumFractionDigits: digits }));
  }
  return numberFormats.get(key).format(value);
}
function saveView() {
  const { scene, ...view } = state;
  try {
    viewStorage?.setItem(viewKey, JSON.stringify({ ...view, coverage: { height: coverageHeight, resolution: coverageResolution, metric: coverageMetric } }));
  } catch {
    return;
  }
}
function adoptRoom(snapshot) {
  const sourceId = state.scene.sources[state.source]?.id;
  const receiverId = state.scene.receivers[state.receiver]?.id;
  const source = snapshot.scene.sources.findIndex(({ id }) => id === sourceId);
  const receiver = snapshot.scene.receivers.findIndex(({ id }) => id === receiverId);
  roomState = snapshot;
  state = { ...state, scene: snapshot.scene, source: Math.max(0, source), receiver: Math.max(0, receiver) };
  saveView();
}
async function receiveRoom(announce = true) {
  if (roomPending || drag) {
    roomSyncQueued = true;
    return;
  }
  roomSyncQueued = false;
  const snapshot = await journal.refresh();
  if (roomPending || drag) {
    roomSyncQueued = true;
    return;
  }
  if (snapshot.revision < roomState.revision || (snapshot.revision === roomState.revision && snapshot.durable === roomState.durable)) return;
  const restoredStorage = !roomState.durable && snapshot.durable;
  adoptRoom(snapshot);
  if (announce) roomNotice = snapshot.durable ? t(restoredStorage ? "roomStorageRecovered" : "roomSynced") : "";
  updateAudio(render());
}

function notifyRoom(revision) {
  try {
    if (roomUpdates) roomUpdates.postMessage(revision);
    else browserStorage("localStorage")?.setItem(roomNotificationKey, String(revision));
  } catch {}
}

async function applyRoomEvent(event, proposed, onAccepted) {
  if (roomPending || drag) {
    render();
    return false;
  }
  const expected = roomState.revision;
  roomPending = true;
  roomNotice = "";
  if (proposed) state = proposed;
  updateAudio(render());
  const outcome = await journal.submit(expected, event);
  roomPending = false;
  const latest = journal.read();
  if (outcome.accepted) onAccepted?.();
  adoptRoom(latest);
  if (!outcome.accepted && latest.revision !== expected) roomNotice = t("roomConflict");
  updateAudio(render());
  if (outcome.accepted && outcome.snapshot.durable) notifyRoom(outcome.snapshot.revision);
  if (roomSyncQueued) void receiveRoom();
  return outcome.accepted;
}
async function commit(next, { imported = false } = {}) {
  if (imported && roomPending) return false;
  if (validateScene(next.scene).length) {
    message = t("invalidEdit");
    render();
    return false;
  }
  const acceptImport = imported ? () => {
    state = next;
    mixes.current = { muted: [], solo: [] };
    saveMix();
  } : undefined;
  if (JSON.stringify(next.scene) !== JSON.stringify(state.scene)) {
    return applyRoomEvent({ kind: "room.changed", scene: next.scene }, imported ? undefined : next, acceptImport);
  }
  if (acceptImport) acceptImport();
  else state = next;
  saveView();
  updateAudio(render());
  return true;
}
function history(direction) {
  return applyRoomEvent({ kind: direction === "undo" ? "room.undone" : "room.redone" });
}
function change(fn) {
  const next = structuredClone(state);
  fn(next);
  return commit(next);
}
function selected() {
  return { source: state.scene.sources[state.source], receiver: state.scene.receivers[state.receiver] };
}
let cachedSimulation;
function result() {
  const { source, receiver } = selected();
  const scene = {
    room: state.scene.room,
    sources: audioScope === "all" ? state.scene.sources : [source],
    receivers: [receiver],
  };
  const key = JSON.stringify(scene);
  if (cachedSimulation?.key === key) return cachedSimulation.analysis;
  let analysis = null;
  try {
    analysis = simulate(scene);
  } catch {
    analysis = null;
  }
  cachedSimulation = { key, analysis };
  return analysis;
}
function pairOf(result) {
  const { source, receiver } = selected();
  return result?.pairs.find((p) => p.sourceId === source?.id && p.receiverId === receiver?.id);
}
function audition(r = result()) {
  const data = auditionReference ? comparison() : null;
  if (data) {
    const pairs = audioScope === "all" ? filteredPairs(data.analysis.pairs.filter((p) => p.receiverId === data.pair.receiverId)) : data.pair;
    return { analysis: data.analysis, pairs, pair: data.pair };
  }
  return { analysis: r, pairs: audioPairs(r), pair: pairOf(r) };
}
Object.assign(words.en, { spectrumTitle: "Headphone frequency response", spectrumHelp: "Full modeled room impulse for the auditioned room and source mix. One-sixth-octave mean energy, in dB relative to unity. This is not measured SPL and does not include the headphone monitor filter.", spectrumStart: "Calculate response", spectrumCancel: "Cancel response", spectrumReady: "Calculate the response for the current audition.", spectrumRunning: "Calculating response", spectrumComplete: "Response calculated", spectrumCancelled: "Response cancelled", spectrumError: "Response unavailable", spectrumNoSources: "Select at least one source for this response.", spectrumContext: "Audition", spectrumInspect: "Inspect frequency", spectrumCsv: "Download response CSV", spectrumLeft: "Left ear · solid", spectrumRight: "Right ear · dashed", spectrumResolution: "FFT resolution", spectrumRate: "Sample rate", spectrumUnavailable: "Unavailable" });
Object.assign(words.de, { spectrumTitle: "Kopfhörer-Frequenzgang", spectrumHelp: "Vollständige modellierte Raumimpulsantwort des gewählten Raums und der Quellenmischung. Mittlere Energie in Sechstoktaven, in dB relativ zu Eins. Dies ist kein gemessener Schalldruckpegel und enthält den Kopfhörer-Abhörfilter nicht.", spectrumStart: "Frequenzgang berechnen", spectrumCancel: "Berechnung abbrechen", spectrumReady: "Frequenzgang für die aktuelle Auswahl berechnen.", spectrumRunning: "Frequenzgang wird berechnet", spectrumComplete: "Frequenzgang berechnet", spectrumCancelled: "Berechnung abgebrochen", spectrumError: "Frequenzgang nicht verfügbar", spectrumNoSources: "Mindestens eine Quelle für diesen Frequenzgang auswählen.", spectrumContext: "Abhörwahl", spectrumInspect: "Frequenz untersuchen", spectrumCsv: "Frequenzgang als CSV herunterladen", spectrumLeft: "Linkes Ohr · durchgezogen", spectrumRight: "Rechtes Ohr · gestrichelt", spectrumResolution: "FFT-Auflösung", spectrumRate: "Abtastrate", spectrumUnavailable: "Nicht verfügbar" });
let spectrumRunKey = null, spectrumIndex = 0;
const spectrum = createSpectrumController({ onChange: () => updateSpectrum() });
function spectrumInput(r = result()) {
  const value = audition(r);
  return value.pair && value.analysis && (!Array.isArray(value.pairs) || value.pairs.length) ? value : null;
}
function impulseSelectionKey(value) {
  return value ? JSON.stringify([mixOrigin(), audioScope, value.pair.receiverHeading, value.pairs, value.analysis.bands]) : null;
}
function wavSelectionKey(value) {
  return state.mode === "dry" ? JSON.stringify(["dry"]) : value ? JSON.stringify([state.mode, impulseSelectionKey(value)]) : null;
}
function spectrumKey() {
  return impulseSelectionKey(spectrumInput());
}
Object.assign(words.en, { iaccTitle: "Headphone interaural correlation", iaccHelp: "Maximum absolute normalized correlation between the rendered left and right ear signals, searched within ±1 ms. A higher value means greater similarity; it is not a spatial-quality score. Early is 0–80 ms after the earliest direct arrival, late is 80 ms to the end, and full covers the response from that arrival. A positive lag means the right ear follows. A dash means either ear has insufficient energy. This uses the full modeled room impulse, without the headphone monitor filter.", iaccStart: "Calculate correlation", iaccCancel: "Cancel correlation", iaccReady: "Calculate correlation for the current audition.", iaccRunning: "Calculating correlation", iaccComplete: "Correlation calculated", iaccCancelled: "Correlation cancelled", iaccError: "Correlation unavailable", iaccCsv: "Download correlation CSV", iaccEarly: "Early", iaccLate: "Late", iaccFull: "Full", iaccCoefficient: "Correlation", iaccLag: "Lag (ms)", iaccOnset: "Direct onset", iaccDuration: "Rendered duration" });
Object.assign(words.de, { iaccTitle: "Interaurale Kopfhörerkorrelation", iaccHelp: "Maximale absolute normalisierte Korrelation der modellierten Signale am linken und rechten Ohr innerhalb ±1 ms. Ein höherer Wert bedeutet größere Ähnlichkeit und ist keine Bewertung der Raumqualität. Früh: 0–80 ms nach der frühesten Direktankunft, spät: 80 ms bis zum Ende, gesamt: ab dieser Ankunft. Ein positiver Zeitversatz bedeutet, dass das rechte Ohr folgt. Ein Strich bedeutet unzureichende Energie an mindestens einem Ohr. Verwendet wird die vollständige Raumimpulsantwort ohne Kopfhörer-Abhörfilter.", iaccStart: "Korrelation berechnen", iaccCancel: "Berechnung abbrechen", iaccReady: "Korrelation für die aktuelle Auswahl berechnen.", iaccRunning: "Korrelation wird berechnet", iaccComplete: "Korrelation berechnet", iaccCancelled: "Berechnung abgebrochen", iaccError: "Korrelation nicht verfügbar", iaccCsv: "Korrelation als CSV herunterladen", iaccEarly: "Früh", iaccLate: "Spät", iaccFull: "Gesamt", iaccCoefficient: "Korrelation", iaccLag: "Zeitversatz (ms)", iaccOnset: "Direktankunft", iaccDuration: "Berechnete Dauer" });
let iaccRunKey = null;
const iacc = createSpectrumController({ kind: "correlation", onChange: () => updateIacc() });
function auditionContext(input) {
  if (!input) return "";
  const pairs = Array.isArray(input.pairs) ? input.pairs : [input.pairs];
  return `${t("spectrumContext")}: ${t(mixOrigin() === "reference" ? "reference" : "currentRoom")} · ${t(audioScope === "all" ? "scopeAll" : "scopeSelected")} · ${pairs.map((pair) => pair.sourceId).join(", ")} → ${input.pair.receiverId}`;
}
function iaccPanel() {
  return `<section class="card analysis-card" data-iacc-panel><div class="chart-head"><div><h3>${t("iaccTitle")}</h3><p>${t("iaccHelp")}</p></div></div><div class="actions"><button class="button" data-action="iacc-start">${t("iaccStart")}</button><button class="button" data-action="iacc-cancel" disabled>${t("iaccCancel")}</button></div><p class="hint" data-iacc-context></p><div data-iacc-result data-managed-content></div></section>`;
}
function updateIacc(input = spectrumInput()) {
  const target = document.querySelector("[data-iacc-result]"); if (!target) return;
  const value = iacc.value(), running = value?.status === "running";
  const context = document.querySelector("[data-iacc-context]"); if (context) context.textContent = auditionContext(input);
  const start = document.querySelector('[data-action="iacc-start"]'), cancel = document.querySelector('[data-action="iacc-cancel"]');
  updateJobButtons(start, cancel, !!input && !running && !roomEditPending(), running);
  if (!input || !value) {
    updateMarkup(target, `<p class="hint" role="status">${t(input ? "iaccReady" : "spectrumNoSources")}</p>`);
    return;
  }
  const status = running ? t("iaccRunning") + " · " + Math.round(100 * Math.max(0, Math.min(1, value.progress || 0))) + "%" : t({complete:"iaccComplete",cancelled:"iaccCancelled",error:"iaccError"}[value.status]);
  let content = `<p class="hint" role="status">${status}</p>`;
  if (running) content += `<progress aria-label="${t("iaccRunning")}" value="${Math.max(0, Math.min(1, value.progress || 0))}" max="1"></progress>`;
  if (value.status === "complete" && value.result?.bands?.length) {
    const result = value.result, fields = ["early", "late", "full"];
    const headings = fields.flatMap((field) => [t({early:"iaccEarly",late:"iaccLate",full:"iaccFull"}[field]) + " · " + t("iaccCoefficient"), t({early:"iaccEarly",late:"iaccLate",full:"iaccFull"}[field]) + " · " + t("iaccLag")]);
    const format = (v, digits) => Number.isFinite(v) ? number(v, digits) : "—";
    content += `<button class="button" data-action="iacc-csv" ${roomEditPending() ? "disabled" : ""}>${t("iaccCsv")}</button><p class="hint">${t("iaccOnset")}: ${number(result.onsetSeconds * 1000, 1)} ms · ${t("iaccDuration")}: ${number(result.durationSeconds, 2)} s · ${t("spectrumRate")}: ${number(result.sampleRate, 0)} Hz</p><div class="spectrum-table" tabindex="0" role="region" aria-label="${t("iaccTitle")}"><table><thead><tr><th scope="col">${t("frequency")} (Hz)</th>${headings.map((label)=>`<th scope="col">${label}</th>`).join("")}</tr></thead><tbody>${result.bands.map((band)=>`<tr data-iacc-row><th scope="row">${band.frequencyHz === null ? t("broadband") : number(band.frequencyHz, 0)}</th>${fields.map((field)=>`<td>${format(band[field]?.coefficient, 3)}</td><td>${format(band[field]?.lagSeconds == null ? null : band[field].lagSeconds * 1000, 3)}</td>`).join("")}</tr>`).join("")}</tbody></table></div>`;
  }
  updateMarkup(target, content);
}
function spectrumPanel() {
  return `<section class="card analysis-card" data-spectrum-panel><div class="chart-head"><div><h3>${t("spectrumTitle")}</h3><p>${t("spectrumHelp")}</p></div></div><div class="actions"><button class="button" data-action="spectrum-start">${t("spectrumStart")}</button><button class="button" data-action="spectrum-cancel" disabled>${t("spectrumCancel")}</button></div><p class="hint" data-spectrum-context></p><div data-spectrum-result data-managed-content></div></section>`;
}
function spectrumText(band) {
  const level = (value) => Number.isFinite(value) ? number(value, 1) + " dB" : t("spectrumUnavailable");
  return number(band.frequencyHz, 1) + " Hz · " + t("spectrumLeft") + ": " + level(band.leftDb) + " · " + t("spectrumRight") + ": " + level(band.rightDb);
}
function inspectSpectrum(input) {
  const data = spectrum.value()?.result?.bands;
  if (!data?.length) return;
  spectrumIndex = Math.max(0, Math.min(data.length - 1, Number(input.value)));
  const summary = spectrumText(data[spectrumIndex]);
  input.setAttribute("aria-valuetext", summary);
  const readout = document.querySelector("[data-spectrum-value]"); if (readout) readout.textContent = summary;
  const marker = document.querySelector("[data-spectrum-marker]");
  if (marker) {
    const x = 45 + 510 * Math.log(data[spectrumIndex].frequencyHz / data[0].frequencyHz) / Math.max(1e-12, Math.log(data.at(-1).frequencyHz / data[0].frequencyHz));
    marker.setAttribute("x1", x); marker.setAttribute("x2", x);
  }
}
function updateSpectrum(input = spectrumInput()) {
  const target = document.querySelector("[data-spectrum-result]"); if (!target) return;
  const value = spectrum.value(), running = value?.status === "running", available = !!input;
  const context = document.querySelector("[data-spectrum-context]");
  if (context) {
    context.textContent = auditionContext(input);
  }
  const start = document.querySelector('[data-action="spectrum-start"]'), cancel = document.querySelector('[data-action="spectrum-cancel"]');
  updateJobButtons(start, cancel, available && !running && !roomEditPending(), running);
  if (!available || !value) {
    updateMarkup(target, `<p class="hint" role="status">${t(available ? "spectrumReady" : "spectrumNoSources")}</p>`);
    return;
  }
  const status = running ? t("spectrumRunning") + " · " + Math.round(100 * Math.max(0, Math.min(1, value.progress || 0))) + "%" : t({ complete: "spectrumComplete", cancelled: "spectrumCancelled", error: "spectrumError" }[value.status]);
  let content = `<p class="hint" role="status">${status}</p>`;
  if (running) content += `<progress aria-label="${t("spectrumRunning")}" value="${Math.max(0, Math.min(1, value.progress || 0))}" max="1"></progress>`;
  const data = value.result?.bands;
  if (value.status === "complete" && data?.length) {
    spectrumIndex = Math.max(0, Math.min(spectrumIndex, data.length - 1));
    const levels = data.flatMap(({leftDb,rightDb}) => [leftDb,rightDb]).filter(Number.isFinite), lo = levels.length ? Math.min(...levels) : -1, hi = levels.length ? Math.max(...levels) : 1, span = Math.max(1, hi - lo);
    const x = (f) => 45 + 510 * Math.log(f / data[0].frequencyHz) / Math.max(1e-12, Math.log(data.at(-1).frequencyHz / data[0].frequencyHz));
    const y = (v) => 120 - 90 * (v - lo) / span;
    const line = (ear) => { let open = false; return data.map((band) => { const v = band[ear]; if (!Number.isFinite(v)) { open = false; return ""; } const point = (open ? "L" : "M") + x(band.frequencyHz) + " " + y(v); open = true; return point; }).join(" "); };
    const shown = (v) => Number.isFinite(v) ? number(v, 1) : "—";
    content += `<button class="button" data-action="spectrum-csv" ${roomEditPending() ? "disabled" : ""}>${t("spectrumCsv")}</button><p class="hint">${t("spectrumLeft")} · ${t("spectrumRight")} · ${t("spectrumResolution")}: ${number(value.result.resolutionHz, 1)} Hz · ${t("spectrumRate")}: ${number(value.result.sampleRate, 0)} Hz</p><svg class="spectrum-chart" viewBox="0 0 600 155" aria-hidden="true"><path d="M45 25V120H555" class="axis"/><path d="${line("leftDb")}" class="left"/><path d="${line("rightDb")}" class="right"/><line data-spectrum-marker x1="${x(data[spectrumIndex].frequencyHz)}" x2="${x(data[spectrumIndex].frequencyHz)}" y1="25" y2="120" class="marker"/><text x="45" y="18">${shown(hi)} dB</text><text x="45" y="140">${shown(lo)} dB · ${number(data[0].frequencyHz, 0)} Hz</text><text x="555" y="140" text-anchor="end">${number(data.at(-1).frequencyHz, 0)} Hz</text></svg><label class="field"><span>${t("spectrumInspect")}</span><input class="range" type="range" min="0" max="${data.length - 1}" step="1" value="${spectrumIndex}" data-spectrum-inspect aria-valuetext="${escapeHtml(spectrumText(data[spectrumIndex]))}"></label><p class="hint" data-spectrum-value aria-live="polite">${spectrumText(data[spectrumIndex])}</p><div class="spectrum-table" tabindex="0" role="region" aria-label="${t("spectrumTitle")}"><table><thead><tr><th scope="col">${t("frequency")} (Hz)</th><th scope="col">${t("spectrumLeft")} (dB)</th><th scope="col">${t("spectrumRight")} (dB)</th></tr></thead><tbody>${data.map((band) => `<tr data-spectrum-row><th scope="row">${number(band.frequencyHz, 1)}</th><td>${shown(band.leftDb)}</td><td>${shown(band.rightDb)}</td></tr>`).join("")}</tbody></table></div>`;
  }
  updateMarkup(target, content);
}
function updateAudio(r = result(), isolate = false) {
  const { analysis, pairs, pair } = audition(r);
  if (player.playing && pairs) player.update(pairs, analysis.bands, { signal: state.signal, buffer, heading: (pair.receiverHeading * Math.PI) / 180, mode: state.mode, volume: state.volume, isolate });
}
function download(name, blob) {
  const url = URL.createObjectURL(blob),
    a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
function field(label, path, value, min, max, step = "0.1", accessibleName = "") {
  return `<label class="field"><span>${label}</span><input class="control" type="number" data-path="${path}" value="${value}" min="${min}" max="${max}" step="${step}" ${accessibleName ? 'aria-label="' + escapeHtml(accessibleName) + '"' : ""}></label>`;
}
Object.assign(words.en, { sourceDirectivity: "Source directivity", sourceOmni: "Omnidirectional", sourceCardioid: "Cardioid", sourcePointingHelp: "0° points along +y; +90° points along +x. The cardioid has a 40 dB front-to-rear level ratio and uses 3D departure direction. The wedge indicates its forward direction.", sourceOrientation: "Source orientation", listenerOrientation: "Listener orientation" });
Object.assign(words.de, { sourceDirectivity: "Quellenrichtwirkung", sourceOmni: "Kugelcharakteristik", sourceCardioid: "Nierencharakteristik", sourcePointingHelp: "0° zeigt entlang +y; +90° zeigt entlang +x. Die Niere hat ein Vorne-hinten-Pegelverhältnis von 40 dB und berücksichtigt die dreidimensionale Abstrahlrichtung. Der Keil zeigt die Vorwärtsrichtung.", sourceOrientation: "Quellenausrichtung", listenerOrientation: "Ausrichtung der Hörposition" });
function objectFields(kind) {
  const items = kind === "source" ? state.scene.sources : state.scene.receivers,
    index = state[kind],
    o = items[index];
  if (!o) return "";
  const title = t(kind === "source" ? "source" : "listener");
  return `<section class="group" aria-labelledby="${kind}-heading"><div class="object-header"><h3 id="${kind}-heading">${title}</h3><div class="actions"><button class="tiny" data-action="add-${kind}" ${items.length >= MAX_POINTS ? "disabled" : ""}>+ ${t("add")}</button> <button class="tiny" data-action="remove-${kind}" aria-label="${t(kind === "source" ? "removeSource" : "removeListener")}" ${items.length === 1 ? "disabled" : ""}>−</button></div></div><label class="field"><span>${t(kind === "source" ? "selectSource" : "selectListener")}</span><select class="control" data-select="${kind}">${items.map((item, i) => `<option value="${i}" ${i === index ? "selected" : ""}>${title} ${i + 1}</option>`).join("")}</select></label><div class="grid3">${["x", "y", "z"].map((axis) => field(axis.toUpperCase() + " · m", kind + ".position." + axis, o.position[axis], 0, state.scene.room[axis === "x" ? "width" : axis === "y" ? "depth" : "height"], "0.1", title + " " + (index + 1) + ", " + axis.toUpperCase() + " · m")).join("")}</div>${kind === "source" ? `${field(t("power"), "source.power", o.power, 0.01, 100)}<label class="field"><span>${t("sourceDirectivity")}</span><select class="control" data-select="sourceDirectivity"><option value="omni" ${o.directivity === "omni" ? "selected" : ""}>${t("sourceOmni")}</option><option value="cardioid" ${o.directivity === "cardioid" ? "selected" : ""}>${t("sourceCardioid")}</option></select></label>${field(t("sourceOrientation") + " · °", "source.heading", o.heading, -180, 180, 1)}<p class="hint">${t("sourcePointingHelp")}</p>` : field(t("listenerOrientation") + " · °", "receiver.heading", o.heading, -180, 180, 1)}</section>`;
}
function diagram(p) {
  const room = state.scene.room,
    { source, receiver } = selected(),
    x = (v) => 60 + (v / room.width) * 480,
    y = (v) => 310 - (v / room.depth) * 250;
  const s = source?.position,
    l = receiver?.position;
  const lines =
    (state.showPaths || selectedPath) && p && s && l
      ? p.reflections
          .map((q) => {
            const inspected = selectedPath === pathKey(q);
            if (!state.showPaths && !inspected) return "";
            const points = [s, ...q.points, l].map((v) => x(v.x) + "," + y(v.y)).join(" ");
            return `<polyline points="${points}" fill="none" ${inspected ? 'stroke="#933e1c" stroke-width="4" data-inspected-path="true"' : 'stroke="#a96338" stroke-width="1.5" stroke-dasharray="5 6"'}/>`;
          })
          .join("")
      : "";
  const sourceCone = s && source.directivity === "cardioid" ? (() => {
    const angle = source.heading * Math.PI / 180, sx = x(s.x), sy = y(s.y), point = (offset, length) => [sx + length * Math.sin(angle + offset), sy - length * Math.cos(angle + offset)].join(",");
    return `<g data-source-cone="0" pointer-events="none"><polyline points="${point(-Math.PI / 6, 30)} ${sx},${sy} ${point(Math.PI / 6, 30)}" fill="none" stroke="#8a3c1b" stroke-width="2"/><line x1="${sx}" y1="${sy}" x2="${sx + 36 * Math.sin(angle)}" y2="${sy - 36 * Math.cos(angle)}" stroke="#8a3c1b" stroke-width="2"/></g>`;
  })() : "";
  return `<svg viewBox="0 0 600 370" role="img" aria-label="${t("plan")}"><defs><pattern id="grid" width="24" height="24" patternUnits="userSpaceOnUse"><path d="M24 0H0V24" fill="none" stroke="#e4ebe0" stroke-width="1"/></pattern></defs><rect width="600" height="370" fill="url(#grid)"/><rect x="60" y="60" width="480" height="250" fill="#eaf0e5" stroke="#7f9d83" stroke-width="3"/>${lines}${sourceCone}${s && l ? `<line x1="${x(s.x)}" y1="${y(s.y)}" x2="${x(l.x)}" y2="${y(l.y)}" stroke="#477c63" stroke-width="${selectedPath === "direct" ? 4 : 2}" ${selectedPath === "direct" ? 'data-inspected-path="true"' : ""}/>` : ""}${s ? `<g data-drag="source" style="cursor:grab"><circle cx="${x(s.x)}" cy="${y(s.y)}" r="15" fill="#fff" opacity=".7"/><circle cx="${x(s.x)}" cy="${y(s.y)}" r="8" fill="#d28759"/><text x="${x(s.x) + 15}" y="${y(s.y) - 12}" fill="#734a38" font-size="11">${t("source")}</text></g>` : ""}${l ? `<g data-drag="receiver" style="cursor:grab"><circle cx="${x(l.x)}" cy="${y(l.y)}" r="15" fill="#fff" opacity=".7"/><line x1="${x(l.x)}" y1="${y(l.y)}" x2="${x(l.x) + 22 * Math.sin((receiver.heading * Math.PI) / 180)}" y2="${y(l.y) - 22 * Math.cos((receiver.heading * Math.PI) / 180)}" stroke="#285e4c" stroke-width="3"/><circle cx="${x(l.x)}" cy="${y(l.y)}" r="8" fill="#3e7861"/><text x="${x(l.x) + 15}" y="${y(l.y) - 12}" fill="#47715a" font-size="11">${t("listener")}</text></g>` : ""}<text x="300" y="335" text-anchor="middle" fill="#55645a" font-size="10">${number(room.width, 1)} m</text><text x="30" y="188" text-anchor="middle" fill="#55645a" font-size="10" transform="rotate(-90 30 188)">${number(room.depth, 1)} m</text></svg>`;
}
function chart(r) {
  const bands = r?.bands || [],
    max = Math.max(1, ...bands.map((b) => b.rt60 || 0)),
    points = bands.map((b, i) => `${55 + i * 95},${120 - ((b.rt60 || 0) / max) * 95}`).join(" ");
  return `<svg class="chart" viewBox="0 0 600 150" role="img" aria-label="${t("decay")}"><path d="M45 25H550 M45 72H550 M45 120H550" stroke="#edf1eb"/><polyline points="${points}" fill="none" stroke="#579574" stroke-width="2.5"/>${bands.map((b, i) => `<circle cx="${55 + i * 95}" cy="${120 - ((b.rt60 || 0) / max) * 95}" r="4" fill="#579574"/><text x="${55 + i * 95}" y="144" text-anchor="middle" font-size="10" fill="#55645a">${b.frequency >= 1000 ? b.frequency / 1000 + "k" : b.frequency}</text>`).join("")}</svg>`;
}
Object.assign(words.en, {
  arrivalPlay: "Play arrival clicks",
  arrivalPause: "Pause arrival clicks",
  arrivalPosition: "Arrival timeline",
  arrivalTransportHelp: "Geometric clicks represent direct and reflected arrivals only. Scrub or use arrow keys to seek; this is separate from room auralization.",
});
Object.assign(words.de, {
  arrivalPlay: "Ankunftsklicks abspielen",
  arrivalPause: "Ankunftsklicks pausieren",
  arrivalPosition: "Ankunftszeitachse",
  arrivalTransportHelp: "Geometrische Klicks stellen nur direkte und reflektierte Ankünfte dar. Ziehen oder Pfeiltasten zum Spulen; diese Vorschau ist unabhängig von der Raumauralisierung.",
});
function updateArrivalCursor(value, duration) {
  const slider = document.querySelector("[data-arrival-seek]"),
    cursor = document.querySelector("[data-arrival-cursor]"),
    label = document.querySelector("[data-arrival-time]");
  if (slider) {
    slider.value = value;
    slider.setAttribute("aria-valuetext", number(value * 1000, 1) + " ms");
  }
  if (cursor) {
    const x = 45 + (duration ? value / duration : 0) * 500;
    cursor.setAttribute("x1", x);
    cursor.setAttribute("x2", x);
  }
  if (label) label.textContent = number(value * 1000, 1) + " / " + number(duration * 1000, 1) + " ms";
}
const arrivalsTransport = createArrivalTransport({
  onTick: updateArrivalCursor,
  onEnd: () => {
    const button = document.querySelector('[data-action="arrival-play"]');
    if (button) button.textContent = t("arrivalPlay");
  },
});
Object.assign(words.en,{arrivalExport:'Download arrival paths CSV'});
Object.assign(words.de,{arrivalExport:'Ankunftswege als CSV herunterladen'});
function arrivalChart(p) {
  if (!p) return "";
  arrivalsTransport.setPair(p);
  const arrivals = [p.direct, ...p.reflections],
    maxTime = arrivalsTransport.duration,
    maxEnergy = Math.max(...arrivals.map((a) => a.energy), 0.000001);
  return `<svg class="chart" viewBox="0 0 600 150" role="img" aria-label="${t("arrivals")}"><path d="M45 120H560 M45 25V120" stroke="#dce6da"/>${arrivals.map((a, i) => `<line x1="${45 + (a.delay / maxTime) * 500}" y1="120" x2="${45 + (a.delay / maxTime) * 500}" y2="${120 - (a.energy / maxEnergy) * 90}" stroke="${i ? "#d2a06c" : "#477c63"}" stroke-width="3"/>`).join("")}<line data-arrival-cursor x1="${45 + (arrivalsTransport.position / maxTime) * 500}" x2="${45 + (arrivalsTransport.position / maxTime) * 500}" y1="15" y2="120" stroke="#1b4335" stroke-width="2"/><text x="45" y="142" fill="#55645a" font-size="10">0 ms</text><text x="560" y="142" text-anchor="end" fill="#55645a" font-size="10">${number(maxTime * 1000, 1)} ms</text></svg><div class="arrival-transport"><button class="button" data-action="arrival-play">${t(arrivalsTransport.playing ? "arrivalPause" : "arrivalPlay")}</button><button class="button" data-action="arrival-export" ${roomEditPending() ? "disabled" : ""}>${t("arrivalExport")}</button><label class="field"><span>${t("arrivalPosition")} <b data-arrival-time>${number(arrivalsTransport.position * 1000, 1)} / ${number(maxTime * 1000, 1)} ms</b></span><input type="range" class="range" data-arrival-seek min="0" max="${maxTime}" step="0.001" value="${arrivalsTransport.position}" aria-valuetext="${number(arrivalsTransport.position * 1000, 1)} ms"></label></div><p class="hint">${t("arrivalTransportHelp")}</p>`;
}
Object.assign(words.en,{centreTime:'Centre time Ts'});
Object.assign(words.de,{centreTime:'Schwerpunktzeit Ts'});
function centreTimeMs(value){return Number.isFinite(value)?value*1000:null}
Object.assign(words.en, { modesTitle: "Room modes", modesHelp: "Predicted frequencies for a rectangular room with rigid boundaries. These are not measured peaks and the stems do not represent amplitudes.", modesCeiling: "Frequency ceiling (Hz)", modesIndices: "Indices (x, y, z)", modesKind: "Type", modesSelect: "Select mode", modesAxial: "Axial", modesTangential: "Tangential", modesOblique: "Oblique", modesEmpty: "No modes at or below this frequency.", modesTruncated: "Showing the first 64 modes. Lower the ceiling to inspect a smaller range.", modesSelected: "Selected mode", modesCsv: "Download modes CSV", modesCsvHelp: "The CSV includes the frequency ceiling and truncation status. An empty result contains a metadata-only row." });
Object.assign(words.de, { modesTitle: "Raummoden", modesHelp: "Berechnete Frequenzen eines rechteckigen Raums mit starren Begrenzungen. Dies sind keine gemessenen Spitzen und die Linien stellen keine Amplituden dar.", modesCeiling: "Frequenzobergrenze (Hz)", modesIndices: "Indizes (x, y, z)", modesKind: "Typ", modesSelect: "Mode auswählen", modesAxial: "Axial", modesTangential: "Tangential", modesOblique: "Oblique", modesEmpty: "Keine Moden bis zu dieser Frequenz.", modesTruncated: "Die ersten 64 Moden werden angezeigt. Eine niedrigere Obergrenze zeigt einen kleineren Bereich.", modesSelected: "Ausgewählte Mode", modesCsv: "Moden als CSV herunterladen", modesCsvHelp: "Die CSV-Datei enthält Frequenzobergrenze und Kürzungsstatus. Ein leeres Ergebnis enthält eine reine Metadatenzeile." });
Object.assign(words.en, { shapeTitle: "Normalized pressure shape", shapeHelp: "Signed relative pressure for the selected rigid-boundary mode. This is a normalized spatial shape, not a sound level or predicted loudness. Arrow keys inspect points; low y is at the bottom.", shapeHeight: "Slice height (m)", shapeListener: "Use listener height", shapeMarker: "Circle: listener projected onto slice", shapePositive: "Positive · solid", shapeNegative: "Negative · hatched", shapeZero: "Zero · pale", shapePoint: "Selected point", shapeValue: "Normalized pressure" });
Object.assign(words.de, { shapeTitle: "Normalisierte Druckverteilung", shapeHelp: "Vorzeichenbehafteter relativer Druck der gewählten Mode mit starren Begrenzungen. Dies ist eine normalisierte räumliche Verteilung, kein Schallpegel und keine vorhergesagte Lautstärke. Pfeiltasten untersuchen Punkte; kleine y-Werte liegen unten.", shapeHeight: "Schnitthöhe (m)", shapeListener: "Höhe der Hörposition verwenden", shapeMarker: "Kreis: Hörposition auf die Schnittebene projiziert", shapePositive: "Positiv · vollflächig", shapeNegative: "Negativ · schraffiert", shapeZero: "Null · hell", shapePoint: "Ausgewählter Punkt", shapeValue: "Normalisierter Druck" });
let modesCeiling = 200, selectedMode = null, modesCache;
let shapeOpen = false, shapeHeight = null, shapeColumn = 10, shapeRow = 10, shapeCache;
function shapeData(room, mode) {
  shapeHeight = Math.max(0, Math.min(room.height, shapeHeight ?? selected().receiver.position.z));
  const columns = Math.max(21, 2 * mode.indices[0] + 1), rows = Math.max(21, 2 * mode.indices[1] + 1);
  const key = JSON.stringify([room.width, room.depth, room.height, mode.indices, shapeHeight, columns, rows]);
  if (shapeCache?.key !== key) shapeCache = { key, result: modePressureSlice(room, mode.indices, shapeHeight, columns, rows) };
  shapeColumn = Math.min(shapeColumn, columns - 1); shapeRow = Math.min(shapeRow, rows - 1);
  return shapeCache.result;
}
function shapeReadout(data, room) {
  const x = shapeColumn * room.width / (data.columns - 1), y = shapeRow * room.depth / (data.rows - 1), value = data.values[shapeRow * data.columns + shapeColumn];
  return `${t("shapePoint")}: x ${number(x, 2)} m, y ${number(y, 2)} m · ${t("shapeValue")}: <span data-shape-value data-value="${value}">${number(value, 3)}</span>`;
}
function shapeResult(room, mode) {
  if (!mode) return `<p class="hint">${t("modesEmpty")}</p>`;
  const data = shapeData(room, mode), w = 210 / data.columns, h = 210 / data.rows, listener = selected().receiver.position;
  const cells = data.values.map((value, index) => {
    const col = index % data.columns, row = Math.floor(index / data.columns), fill = value < -1e-12 ? "url(#shape-negative)" : value > 1e-12 ? "#9b4827" : "#edf1ec", opacity = Math.abs(value) < 1e-12 ? 1 : 0.3 + 0.7 * Math.abs(value);
    return `<rect data-shape-index="${index}" x="${col*w}" y="${(data.rows-1-row)*h}" width="${w+0.02}" height="${h+0.02}" fill="${fill}" opacity="${opacity}"/>`;
  }).join("");
  const x = (shapeColumn + 0.5) * w, y = (data.rows - shapeRow - 0.5) * h;
  return `<p class="hint">${t("shapeHelp")}</p><p class="hint">${t("shapePositive")} · ${t("shapeNegative")} · ${t("shapeZero")}</p><div class="shape-grid" tabindex="0" role="group" data-shape-grid aria-label="${t("shapeTitle")}" aria-describedby="shape-readout"><svg viewBox="0 0 210 210" aria-hidden="true"><defs><pattern id="shape-negative" width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="5" height="5" fill="#d5e0e9"/><rect width="2" height="5" fill="#315e8a"/></pattern></defs>${cells}<circle cx="${(listener.x / room.width * (data.columns - 1) + 0.5) * w}" cy="${(data.rows - 0.5 - listener.y / room.depth * (data.rows - 1)) * h}" r="3" fill="white" stroke="#182c26" stroke-width="1.5" pointer-events="none"/><circle data-shape-selected cx="${x}" cy="${y}" r="${Math.max(1.3, Math.min(w,h)*0.45)}" fill="none" stroke="#111" stroke-width="1.3" pointer-events="none"/></svg></div><p class="hint">${t("shapeMarker")}</p><p class="hint" id="shape-readout" data-shape-readout aria-live="polite">${shapeReadout(data, room)}</p>`;
}
function shapePanel(room, mode) {
  if (shapeOpen) shapeHeight = Math.max(0, Math.min(room.height, shapeHeight ?? selected().receiver.position.z));
  return `<details class="group mode-shape" data-mode-shape ${shapeOpen ? "open" : ""}><summary>${t("shapeTitle")}</summary><label class="field modes-ceiling"><span>${t("shapeHeight")}</span><input class="control" type="number" min="0" max="${room.height}" step="any" value="${shapeHeight ?? selected().receiver.position.z}" data-shape-height></label><button class="button" data-action="shape-listener">${t("shapeListener")}</button><div data-shape-result>${shapeOpen ? shapeResult(room, mode) : ""}</div></details>`;
}
function updateModeShape() {
  const target = document.querySelector("[data-shape-result]");
  if (!target || !shapeOpen) return;
  const mode = currentModes(state.scene.room).modes.find((item) => item.indices.join(",") === selectedMode);
  target.innerHTML = shapeResult(state.scene.room, mode);
}
function updateShapePoint() {
  const data = shapeCache?.result, room = state.scene.room, readout = document.querySelector("[data-shape-readout]"), marker = document.querySelector("[data-shape-selected]");
  if (!data || !readout || !marker) return;
  readout.innerHTML = shapeReadout(data, room);
  marker.setAttribute("cx", (shapeColumn + 0.5) * 210 / data.columns);
  marker.setAttribute("cy", (data.rows - shapeRow - 0.5) * 210 / data.rows);
}
function modeKind(mode) {
  return t({ axial: "modesAxial", tangential: "modesTangential", oblique: "modesOblique" }[mode.kind]);
}

function modeSummary(mode) {
  return t("modesSelected") + " · (" + mode.indices.join(", ") + ") · " + number(mode.frequencyHz, 1) + " Hz · " + modeKind(mode);
}

function revealMode(target, table) {
  const item = target.getBoundingClientRect(), bounds = table.getBoundingClientRect();
  if (item.top < bounds.top) table.scrollTop += item.top - bounds.top - 2;
  else if (item.bottom > bounds.bottom) table.scrollTop += item.bottom - bounds.bottom + 2;
}

function inspectMode(target) {
  const mode = modesCache?.result.modes.find((item) => item.indices.join(",") === target.dataset.modeId);
  const panel = target.closest("[data-room-modes]");
  if (!mode || !panel) return;
  selectedMode = target.dataset.modeId;
  const previous = panel.querySelector("[data-mode-stem].selected");
  previous?.classList.remove("selected");
  previous?.setAttribute("y2", 40);
  const next = panel.querySelector('[data-mode-stem="' + selectedMode + '"]');
  next?.classList.add("selected");
  next?.setAttribute("y2", 22);
  if (next) next.parentNode.append(next);
  panel.querySelector("[data-mode-summary]").textContent = modeSummary(mode);
  revealMode(target, target.closest(".modes-table"));
  updateModeShape();
}

function currentModes(room) {
  const key = JSON.stringify([room.width, room.depth, room.height, room.temperature, modesCeiling]);
  if (modesCache?.key !== key) modesCache = { key, result: roomModes(room, modesCeiling) };
  return modesCache.result;
}
Object.assign(words.en, { schroederFrequency: "Schroeder frequency", schroederHelp: "Approximate transition based on the mean Sabine RT60 at 500 Hz and 1 kHz." });
Object.assign(words.de, { schroederFrequency: "Schroeder-Frequenz", schroederHelp: "Geschätzter Übergang anhand der mittleren Sabine-Nachhallzeit bei 500 Hz und 1 kHz." });
function modesPanel(room, schroederFrequency) {
  const { modes, truncated } = currentModes(room);
  const id = (mode) => mode.indices.join(",");
  if (!modes.some((mode) => id(mode) === selectedMode)) selectedMode = modes.length ? id(modes[0]) : null;
  const selected = modes.find((mode) => id(mode) === selectedMode);
  const transitionX = schroederFrequency !== null && schroederFrequency <= modesCeiling
    ? 30 + 540 * schroederFrequency / modesCeiling : null;
  const stems = [...modes.filter((mode) => id(mode) !== selectedMode), ...modes.filter((mode) => id(mode) === selectedMode)].map((mode) => `<line data-mode-stem="${id(mode)}" x1="${30 + 540 * mode.frequencyHz / modesCeiling}" x2="${30 + 540 * mode.frequencyHz / modesCeiling}" y1="74" y2="${id(mode) === selectedMode ? 22 : 40}" class="${id(mode) === selectedMode ? "selected" : ""}"/>`).join("");
  return `<section class="card analysis-card" data-room-modes><div class="chart-head"><div><h3>${t("modesTitle")}</h3><p>${t("modesHelp")}</p></div></div><label class="field modes-ceiling"><span>${t("modesCeiling")}</span><input class="control" type="number" min="50" max="500" step="1" value="${modesCeiling}" data-mode-ceiling></label><button class="button" data-action="modes-csv" ${roomEditPending() ? "disabled" : ""}>${t("modesCsv")}</button><p class="hint">${t("modesCsvHelp")}</p><p class="hint" data-schroeder-frequency><strong>${t("schroederFrequency")} · ${schroederFrequency === null ? number(null) : number(schroederFrequency, 1) + " Hz"}</strong><br>${t("schroederHelp")}</p><svg class="modes-chart" viewBox="0 0 600 100" aria-hidden="true"><line x1="30" x2="570" y1="74" y2="74" class="axis"/><g>${stems}</g>${transitionX === null ? "" : `<line x1="${transitionX}" x2="${transitionX}" y1="14" y2="78" class="axis" stroke-dasharray="4 3"/>`}<text x="30" y="94">0 Hz</text><text x="570" y="94" text-anchor="end">${modesCeiling} Hz</text></svg><p class="hint" data-mode-summary aria-live="polite">${selected ? modeSummary(selected) : t("modesEmpty")}</p>${truncated ? `<p class="hint">${t("modesTruncated")}</p>` : ""}${modes.length ? `<div class="modes-table" role="radiogroup" aria-label="${t("modesSelect")}"><table><thead><tr><th scope="col">${t("modesSelect")}</th><th scope="col">${t("modesIndices")}</th><th scope="col">${t("frequency")} (Hz)</th><th scope="col">${t("modesKind")}</th></tr></thead><tbody>${modes.map((mode) => `<tr><td><input type="radio" name="room-mode" data-mode-id="${id(mode)}" aria-label="${t("modesSelect")} (${mode.indices.join(", ")}) · ${number(mode.frequencyHz, 1)} Hz · ${modeKind(mode)}" ${id(mode) === selectedMode ? "checked" : ""}></td><th scope="row">(${mode.indices.join(", ")})</th><td data-mode-frequency>${number(mode.frequencyHz, 1)}</td><td>${modeKind(mode)}</td></tr>`).join("")}</tbody></table></div>` : ""}${shapePanel(room, selected)}</section>`;
}

Object.assign(words.en, { airHumidity: "Relative humidity", airEnabled: "Include air absorption", airHelp: "ISO 9613-1 at octave centers, 101.325 kPa. Humidity remains stored when absorption is off.", airCoefficient: "Air attenuation" });
Object.assign(words.de, { airHumidity: "Relative Luftfeuchtigkeit", airEnabled: "Luftabsorption berücksichtigen", airHelp: "ISO 9613-1 an den Oktavmitten, 101,325 kPa. Die Luftfeuchtigkeit bleibt gespeichert, wenn die Absorption ausgeschaltet ist.", airCoefficient: "Luftdämpfung" });
function metricTable(analysis, pair) {
  if (!pair?.metricsByBand) return "";
  const headings = [`${t("frequency")} (Hz)`, "Sabine RT60 (s)", "Eyring RT60 (s)", `${t("airCoefficient")} (dB/m)`, "EDT (s)", "T20 (s)", "T30 (s)", "C50 (dB)", "C80 (dB)", `${t("centreTime")} (ms)`, `${t("definition")} (%)`, `${t("ratio")} (dB)`];
  const decayTimes = (metrics) => [metrics.edt, metrics.t20, metrics.t30].map((time) => number(time));
  const entries = [
    [`<th scope="row">${t("broadband")}</th>`, "", "", "", ...decayTimes(pair), number(pair.clarity50, 1), number(pair.clarity80, 1), number(centreTimeMs(pair.centreTime),1), number(pair.definition50 == null ? null : pair.definition50 * 100, 1), number(pair.directToReverberant, 1)],
    ...pair.metricsByBand.map((band, index) => [
      `<th scope="row">${band.frequency}</th>`,
      number(analysis.bands[index].rt60),
      number(analysis.bands[index].eyringRt60),
      number(analysis.bands[index].airAttenuationDbPerMeter, 6),
      ...decayTimes(band),
      number(band.clarity50, 1),
      number(band.clarity80, 1),
      number(centreTimeMs(band.centreTime),1),
      number(band.definition50 == null ? null : band.definition50 * 100, 1),
      number(band.directToReverberant, 1),
    ]),
  ];
  return `<details class="band-details" data-fold="bands"><summary>${t("octaveMetrics")}</summary><div class="band-table" tabindex="0" role="region" aria-label="${t("octaveMetrics")}"><table><thead><tr>${headings.map((label) => `<th scope="col">${label}</th>`).join("")}</tr></thead><tbody>${entries.map(([label, ...values]) => `<tr>${label}${values.map((value) => `<td>${value}</td>`).join("")}</tr>`).join("")}</tbody></table></div></details>`;
}

Object.assign(words.en,{guideTitle:'Guided setup',guideIntro:'Use these steps to find the room controls. Changes are saved as you work and can be undone.',guideDimensions:'1. Set room dimensions',guideDimensionsHelp:'Enter width, depth and height, or start with a room preset.',guideSurfaces:'2. Choose surface absorption',guideSurfacesHelp:'Choose each surface and adjust its material or octave coefficients.',guideSource:'3. Place a sound source',guideSourceHelp:'Set its position and power. Add more sources if needed.',guideListener:'4. Place a listener',guideListenerHelp:'Set position and orientation. Add more listeners if needed.',guideListen:'5. Listen and compare',guideListenHelp:'Play a test signal or audio file and explore the analysis.'});
Object.assign(words.de,{guideTitle:'Geführte Einrichtung',guideIntro:'Diese Schritte führen zu den Raumeinstellungen. Änderungen werden gespeichert und können rückgängig gemacht werden.',guideDimensions:'1. Raummaße festlegen',guideDimensionsHelp:'Breite, Tiefe und Höhe eingeben oder mit einer Raumvorlage beginnen.',guideSurfaces:'2. Oberflächenabsorption wählen',guideSurfacesHelp:'Jede Oberfläche auswählen und Material oder Oktavkoeffizienten einstellen.',guideSource:'3. Schallquelle platzieren',guideSourceHelp:'Position und Leistung einstellen. Bei Bedarf weitere Quellen hinzufügen.',guideListener:'4. Hörposition platzieren',guideListenerHelp:'Position und Ausrichtung einstellen. Bei Bedarf weitere Hörpositionen hinzufügen.',guideListen:'5. Hören und vergleichen',guideListenHelp:'Testsignal oder Audiodatei abspielen und die Analyse erkunden.'});
const guideSteps=[['dimensions','guideDimensions','guideDimensionsHelp'],['surfaces','guideSurfaces','guideSurfacesHelp'],['source','guideSource','guideSourceHelp'],['listener','guideListener','guideListenerHelp'],['listen','guideListen','guideListenHelp']];
function setupGuide(){return '<details class="setup-guide" data-fold="setup-guide"><summary>'+t('guideTitle')+'</summary><p>'+t('guideIntro')+'</p><ol>'+guideSteps.map(([id,label,help])=>'<li><button type="button" class="button" data-action="guide-step" data-step="'+id+'">'+t(label)+'</button><span>'+t(help)+'</span></li>').join('')+'</ol></details>'}
function roomEditPending() {
  return roomPending || drag?.moved === true;
}

const geometryInputs = {
  stl: { decode: decodeRoomStl, maximumBytes: MAX_ROOM_STL_BYTES },
  obj: { decode: decodeRoomObj, maximumBytes: MAX_ROOM_OBJ_BYTES },
};
const geometryOutputs = {
  ascii: { encode: encodeRoomStl, suffix: ".stl", mediaType: "model/stl", label: "geometryFormatAscii" },
  binary: { encode: encodeRoomStlBinary, suffix: "-binary.stl", mediaType: "model/stl", label: "geometryFormatBinary" },
  obj: { encode: encodeRoomObj, suffix: ".obj", mediaType: "model/obj", label: "geometryFormatObj" },
};

function roomGeometry() {
  const disabled = roomPending ? "disabled" : "";
  return `<details class="group" data-fold="room-geometry">
    <summary>${t("geometryTitle")}</summary>
    <p class="hint" id="room-geometry-help">${t("geometryHelpFile")}</p>
    <div class="geometry-file-actions">
      <label>${t("geometryUnits")}
        <select data-geometry-units aria-describedby="room-geometry-help">
          ${["auto", ...Object.keys(STL_LENGTH_UNITS)].map(unit => `<option value="${unit}" ${unit === geometryUnit ? "selected" : ""}>${t("geometryUnit" + unit)}</option>`).join("")}
        </select>
      </label>
      <label>${t("geometryUpAxis")}
        <select data-geometry-up-axis aria-describedby="room-geometry-help">
          <option value="z" ${geometryUpAxis === "z" ? "selected" : ""}>${t("geometryUpZ")}</option>
          <option value="y" ${geometryUpAxis === "y" ? "selected" : ""}>${t("geometryUpY")}</option>
        </select>
      </label>
      <label>${t("geometryImportMode")}
        <select data-geometry-import-mode aria-describedby="room-geometry-help">
          <option value="fit" ${geometryImportMode === "fit" ? "selected" : ""}>${t("geometryImportFit")}</option>
          <option value="replace" ${geometryImportMode === "replace" ? "selected" : ""}>${t("geometryImportReplace")}</option>
        </select>
      </label>
      <button type="button" class="button" data-action="geometry-import" aria-describedby="room-geometry-help" ${disabled}>${t("geometryImport")}</button>
      <label>${t("geometryFormat")}
        <select data-geometry-format>
          ${Object.entries(geometryOutputs).map(([format, output]) => `<option value="${format}" ${geometryFormat === format ? "selected" : ""}>${t(output.label)}</option>`).join("")}
        </select>
      </label>
      <button type="button" class="button" data-action="geometry-export" ${roomEditPending() ? "disabled" : ""}>${t("geometryExport")}</button>
    </div>
  </details>`;
}

function render() {
  analysisExport.syncScene(state.scene);
  const exportDisabled = roomEditPending() ? "disabled" : "";
  const active = document.activeElement;
  const attribute = ["path", "select", "preset", "mix-key", "mode-id", "mode-ceiling", "air-absorption", "spectrum-inspect", "shape-height", "shape-grid", "action", "coverage-height", "coverage-grid", "orbit", "specular-order", "arrival-seek", "decay-position", "decay-overlay", "clip-position", "clip-loop", "preview-point", "language-select", "geometry-units", "geometry-up-axis", "geometry-import-mode", "geometry-format", "file"].find((name) => active?.hasAttribute("data-" + name));
  const fold = active?.localName === "summary" ? active.parentElement?.dataset.fold : undefined;
  const focus = attribute
    ? "[data-" + attribute + '="' + CSS.escape(active.getAttribute("data-" + attribute)) + '"]'
    : fold && '[data-fold="' + CSS.escape(fold) + '"] > summary';
  const strip = ".actions, .tabs, .coverage-controls";
  const offset = active?.closest(strip)?.scrollLeft;
  const root = document.querySelector("#app");
  const modeScroll = root.querySelector(".modes-table")?.scrollTop;
  const panes = "[data-pane]";
  const scroll = new Map(Array.from(root.querySelectorAll(panes), (pane) => [pane.dataset.pane, pane.scrollTop]));
  const folded = new Map(Array.from(root.querySelectorAll("[data-fold]"), (item) => [item.dataset.fold, item.open]));
  if (!language) {
    root.innerHTML = `<main class="workspace"><h1>Semio Acoustic</h1><p>Choose language / Sprache wählen</p><div class="actions"><button class="button primary" data-language="en">English</button> <button class="button" data-language="de">Deutsch</button></div></main>`;
    return;
  }
  document.documentElement.lang = language;
  if (coverageHeight > state.scene.room.height) {
    coverageHeight = state.scene.room.height;
    saveView();
  }
  const r = result(),
    p = pairOf(r),
    room = state.scene.room,
    rt = r?.bands.find((b) => b.frequency === 1000)?.rt60;
  const renderableImpulse = spectrumInput(r);
  const impulseKey = wavExport || spectrumRunKey !== null || iaccRunKey !== null ? impulseSelectionKey(renderableImpulse) : null;
  if (wavExport && !wavExport.controller.signal.aborted && wavExport.key !== wavSelectionKey(renderableImpulse)) {
    wavExport.controller.abort();
    message = t("wavStale");
  }
  const wavEnabled = wavExport ? !wavExport.controller.signal.aborted : (state.mode === "dry" || renderableImpulse) && !roomEditPending();
  updateMarkup(root, `<header class="topbar"><div class="brand"><span class="brandmark">◖</span> semio <em>/ acoustic</em></div><div class="top-right"><span role="status">● &nbsp;${escapeHtml(roomNotice || t(roomPending ? "roomSaving" : roomState.durable ? "status" : "unsaved"))}</span><select class="locale" aria-label="Language / Sprache" data-language-select><option value="en" ${language === "en" ? "selected" : ""}>EN</option><option value="de" ${language === "de" ? "selected" : ""}>DE</option></select></div></header><main class="workspace"><div class="intro"><div><div class="eyebrow">${t("workspace")}</div><h1>${t("title")}</h1><p>${t("subtitle")}</p></div><div class="actions"><button class="button" data-action="undo" ${roomState.canUndo && !roomPending ? "" : "disabled"}>${t("undo")}</button><button class="button" data-action="redo" ${roomState.canRedo && !roomPending ? "" : "disabled"}>${t("redo")}</button><button type="button" class="button" data-action="import-project">↥ &nbsp;${t("import")}</button><button class="button" data-action="export-room" ${exportDisabled}>${t("exportRoom")}</button><button class="button primary" data-action="export" ${exportDisabled}>↧ &nbsp;${t("export")}</button></div></div>${setupGuide()}<div class="layout"><aside class="card sidebar" data-pane="room"><div class="card-title"><h2>${t("room")}</h2></div><details class="group" data-fold="presets" open><summary>${t("presets")}</summary><label class="field"><span>${t("choosePreset")}</span><select class="control" data-preset="room"><option value="">—</option>${Object.keys(
    presets,
  )
    .map((k) => '<option value="' + k + '">' + t(k) + "</option>")
    .join(
      "",
    )}</select></label></details><details class="group" data-fold="dimensions" open><summary>${t("dimensions")}</summary><div class="grid3">${["width", "depth", "height"].map((k) => field(t(k) + " · m", "room." + k, room[k], 0.5, 100)).join("")}</div>${field(t("temperature") + " · °C", "room.temperature", room.temperature, -20, 50)}${field(t("airHumidity") + " · %", "room.relativeHumidity", room.relativeHumidity, 10, 100, "any")}<label class="air-toggle"><input type="checkbox" data-air-absorption ${room.airAbsorption ? "checked" : ""}><span>${t("airEnabled")}</span></label><p class="hint">${t("airHelp")}</p><p class="hint" data-sound-speed>${t("speedOfSound")} · ${number(r?.speedOfSound, 1)} m/s</p></details>${roomGeometry()}<details class="group" data-fold="surfaces" open><summary>${t("surfaces")}</summary><label class="field"><span>${t("surface")}</span><select class="control" data-select="surface">${Object.keys(
    room.boundaries,
  )
    .map((k) => `<option value="${k}" ${state.surface === k ? "selected" : ""}>${t(k)}</option>`)
    .join(
      "",
    )}</select></label><label class="field"><span>${t("materials")}</span><select class="control" data-preset="material"><option value="">${t("chooseMaterial")}</option>${materialOptions()}</select></label>${absorptionProfile(room.boundaries[state.surface])}<div class="hint">${t("absorption")}</div><div class="grid3">${OCTAVE_BANDS.map((f, i) => field((f >= 1000 ? f / 1000 + "k" : f) + " Hz", "boundary." + i, room.boundaries[state.surface][i], 0, 1, 0.01)).join("")}</div><p>${t("absorptionHint")}</p></details>${objectFields("source")}${objectFields("receiver")}<button class="button" data-action="reset">${t("reset")}</button></aside><div class="main" data-pane="analysis"><section class="card visual"><div class="visual-head"><div><div class="eyebrow">${t("space")}</div><h2>${t("plan")}</h2><p>${t("planSub")}</p><p>${t("geometryHelp")}</p></div><div class="tabs"><button class="tab ${!view3d ? "active" : ""}" data-action="view-plan" aria-pressed="${!view3d}">${t("top")}</button><button class="tab ${view3d ? "active" : ""}" data-action="view-3d" aria-pressed="${view3d}">${t("view3d")}</button><button class="tab ${state.showPaths ? "active" : ""}" aria-pressed="${state.showPaths}" data-action="paths">${t("paths")}</button></div></div><div class="plan-wrap">${view3d ? preview3d(state.scene, p, { ...orbit, source: state.source, receiver: state.receiver, paths: state.showPaths, selectedPath, sourceLabel: t("previewSource"), receiverLabel: t("listener"), label: t("view3d") + ". " + t("orbitHelp") }) : diagram(p)}<span class="plan-caption">${view3d ? t("orbitHelp") : t("model")}</span></div>${pathInspector(p)}<div class="legend">${view3d ? '<span class="actions"><button class="tiny" data-action="zoom-out" aria-label="' + t("zoomOut") + '">−</button><button class="tiny" data-action="zoom-in" aria-label="' + t("zoomIn") + '">+</button></span>' : ""}<span><i class="dot" style="background:#d28759"></i>${t("source")}</span><span><i class="dot" style="background:#3e7861"></i>${t("listener")}</span><span>— &nbsp;${t("direct")}</span><span>╌ &nbsp;${t("reflection")}</span></div></section><div class="metrics"><article class="card metric"><small>${t("volume")}</small><strong>${number(r?.volume, 1)} <span>m³</span></strong><p>${t("volumeSub")}</p></article><article class="card metric"><small>${t("distance")}</small><strong>${number(p?.distance, 1)} <span>m</span></strong><p>${t("distanceSub")}</p></article><article class="card metric"><small>${t("reverb")}</small><strong>${number(rt, 2)} <span>s</span></strong><p>${t("reverbSub")}</p></article></div><section class="card analysis-card"><div class="chart-head"><div><h3>${t("analytics")}</h3><p>${t("source")} → ${t("listener")}</p></div><div><button class="button" data-action="csv" ${roomEditPending() || analysisExport.current?.status === "running" ? "disabled" : ""}>${t("analyticsExport")}</button><button class="button" data-action="analysis-json" ${roomEditPending() || analysisExport.current?.status === "running" ? "disabled" : ""}>${t("analyticsJson")}</button><button class="button" data-action="csv-cancel" ${analysisExport.current?.status === "running" ? "" : "disabled"}>${t("analyticsCancel")}</button><button class="button" data-action="csv-download" ${exportDisabled} ${analysisExport.current?.status === "done" ? "" : "hidden"}>${analysisDownloadText(analysisExport.current)}</button><p class="hint" data-analysis-export-status role="status">${analysisExportStatus(analysisExport.current)}</p></div></div><div class="metrics"><div class="metric"><small>${t("clarity50")} / ${t("clarity80")}</small><strong>${number(p?.clarity50, 1)} / ${number(p?.clarity80, 1)} <span>dB</span></strong></div><div class="metric"><small>${t("arrival")}</small><strong>${number(p?.direct.delay * 1000, 1)} <span>ms</span></strong><p>${t("centreTime")}: ${number(centreTimeMs(p?.centreTime),1)} ms</p></div><div class="metric"><small>${t("tail")}</small><strong>${number(
    p?.late.reduce((n, b) => n + b.energy / p.late.length, 0),
    4,
  )}</strong></div></div><div class="chart-head"><div><h3>${t("arrivals")}</h3><p>${t("arrivalsSub")}</p></div></div>${arrivalChart(p)}</section><section class="card analysis-card"><div class="chart-head"><div><h3>${t("decay")}</h3><p>${t("decaySub")}</p></div><span class="badge">RT60</span></div>${chart(r)}${metricTable(r, p)}</section>${decayPreview(p, r)}${spectrumPanel()}${iaccPanel()}${modesPanel(room, r?.schroederFrequencyHz ?? null)}${specularPanel()}${comparisonPanel()}${coveragePanel()}</div><aside class="card sidebar right" data-pane="audio"><div><div class="card-title"><h2>${t("listen")}</h2></div><div class="player"><div class="player-top"><button class="play" data-action="play" ${pendingAudioReference ? "disabled" : ""} aria-label="${player.playing ? (buffer ? t("clipPause") : language === "de" ? "Stoppen" : "Stop") : language === "de" ? "Abspielen" : "Play"}">${player.playing ? (buffer ? "Ⅱ" : "■") : "▶"}</button><div><strong>${t("aural")}</strong><small data-player-status>${player.playing ? t(preparingAudio ? "starting" : "playing") : t("ready")}</small></div></div></div><label class="field"><span>${t("signal")}</span><select class="control" data-select="signal">${["pulse", "noise", "speech"].map((k) => `<option value="${k}" ${state.signal === k ? "selected" : ""}>${t(k)}</option>`).join("")}</select></label><button type="button" class="button file-label" data-action="import-audio">${t("file")}</button>${pendingAudioReference ? `<p role="status">${escapeHtml(t("handoffRelink"))} ${escapeHtml(pendingAudioReference.name)}</p><button class="button" data-action="clear-audio">${t("handoffCancel")}</button>` : ""}${clipControls()}${audioReference ? `<button class="button" data-action="export-listening" ${exportDisabled}>${t("handoffExport")}</button><p class="hint">${t("handoffHelp")}</p>` : ""}${audioFileName ? `<div class="status">${escapeHtml(audioFileName)}</div><button class="button" data-action="clear-audio">${t("clearAudio")}</button>` : ""}<div class="status" role="status" data-audio-status>${escapeHtml(message)}</div></div><section class="group"><label class="field"><span>${t("scope")}</span><select class="control" data-select="audioScope" ${state.mode === "dry" ? "disabled" : ""}><option value="selected" ${audioScope === "selected" ? "selected" : ""}>${t("scopeSelected")}</option><option value="all" ${audioScope === "all" ? "selected" : ""}>${t("scopeAll")}</option></select></label><p class="hint">${t("scopeHelp")}</p>${mixPanel()}<label class="field"><span>${t("mode")}</span><select class="control" data-select="mode">${[
    ["room", "roomMode"],
    ["direct", "directMode"],
    ["dry", "dry"],
  ]
    .map(([v, k]) => `<option value="${v}" ${state.mode === v ? "selected" : ""}>${t(k)}</option>`)
    .join(
      "",
    )}</select></label><label class="field"><span>${t("monitor")}</span><select class="control" data-select="monitor"><option value="broadband" ${monitorBand === "broadband" ? "selected" : ""}>${t("monitorBroadband")}</option>${OCTAVE_BANDS.map((frequency) => `<option value="${frequency}" ${monitorBand === String(frequency) ? "selected" : ""}>${frequency} Hz</option>`).join("")}</select></label><p class="hint">${t("monitorHelp")}</p><label class="field"><span>${t("level")} <b>${Math.round(state.volume * 100)}%</b></span><input class="range" type="range" min="0" max="1" step=".01" value="${state.volume}" data-path="volume"></label><button class="button" data-action="wav" ${wavEnabled ? "" : "disabled"}>${t(wavExport ? "cancelWav" : "wav")}</button><p class="hint">${t("wavModeHelp")}</p><p>${t("privacy")}</p></section></aside></div><div class="bottom-note"><span>SEMIO ACOUSTIC</span><span>${t("model")}</span></div></main>`);
  if (specularRunKey !== null && specularRunKey !== specularKey()) {
    specularRunKey = null;
    specular.clear();
  }
  updateSpecular();
  if (spectrumRunKey !== null && spectrumRunKey !== impulseKey) { spectrumRunKey = null; spectrum.clear(); }
  updateSpectrum(renderableImpulse);
  if (iaccRunKey !== null && iaccRunKey !== impulseKey) { iaccRunKey = null; iacc.clear(); }
  updateIacc(renderableImpulse);
  refreshClipClock();
  if (coverage.current && coverage.current.key !== coverageKey() && coverage.current.status === "running") coverage.cancel();
  updateCoverage();
  for (const item of root.querySelectorAll("[data-fold]")) if (folded.has(item.dataset.fold)) item.open = folded.get(item.dataset.fold);
  for (const pane of root.querySelectorAll(panes)) pane.scrollTop = scroll.get(pane.dataset.pane) ?? 0;
  const modeTable = root.querySelector(".modes-table");
  if (modeTable && modeScroll !== undefined) modeTable.scrollTop = modeScroll;
  if (focus) {
    const target = root.querySelector(focus);
    target?.focus({ preventScroll: true });
    if (attribute === "mode-id" && target && modeTable) revealMode(target, modeTable);
    const bar = target?.closest(strip);
    if (bar && offset !== undefined) bar.scrollLeft = offset;
  }
  return r;
}
async function selectPreviewPoint(point) {
  const [kind, indexText] = point.dataset.previewPoint.split(":");
  const index = Number(indexText), items = kind === "source" ? state.scene.sources : kind === "receiver" ? state.scene.receivers : [];
  if (!Number.isInteger(index) || index < 0 || index >= items.length) return;
  point.focus({ preventScroll: true });
  await change((next) => (next[kind] = index));
}
document.addEventListener("click", async (e) => {
  const point = e.target.closest("[data-preview-point]");
  if (point) { await selectPreviewPoint(point); return; }
  const lang = e.target.closest("[data-language]");
  if (lang && supportedLanguage(lang.dataset.language)) {
    language = lang.dataset.language;
    try {
      localStorage.setItem("semio-acoustic-language", language);
    } catch {
      roomNotice = t("unsaved");
    }
    render();
    return;
  }
  const button = e.target.closest("[data-action]");
  if (!button) return;
  const action = button.dataset.action;
  if (action === "mix") {
    const kind = button.dataset.mixKind, index = Number(button.dataset.mixIndex), ids = mixIds(), id = ids[index];
    if (!id || !["muted", "solo"].includes(kind)) return;
    const mix = cleanMix(mixes[mixOrigin()], ids), values = mix[kind];
    mix[kind] = values.includes(id) ? values.filter((value) => value !== id) : [...values, id];
    mixes[mixOrigin()] = mix;
    saveMix();
    updateAudio(result(), true);
    render();
    return;
  }
  if (action === "iacc-csv") {
    if (roomEditPending()) return;
    const value = iacc.value();
    if (value?.status === "complete" && value.result && iaccRunKey === spectrumKey()) download("semio-acoustic-interaural-correlation.csv", new Blob([binauralCorrelationCsv(value.result)], { type: "text/csv;charset=utf-8" }));
    return;
  }
  if (action === "iacc-start") {
    if (roomEditPending()) return;
    const value = spectrumInput(); if (!value) return;
    iaccRunKey = impulseSelectionKey(value);
    iacc.start(structuredClone(value.pairs), structuredClone(value.analysis.bands), { heading: value.pair.receiverHeading * Math.PI / 180 });
    updateIacc(); return;
  }
  if (action === "iacc-cancel") { iacc.cancel(); return; }
  if (action === "spectrum-csv") {
    if (roomEditPending()) return;
    const value = spectrum.value();
    if (value?.status === "complete" && value.result && spectrumRunKey === spectrumKey()) download("semio-acoustic-headphone-response.csv", new Blob([frequencyResponseCsv(value.result)], { type: "text/csv;charset=utf-8" }));
    return;
  }
  if (action === "spectrum-start") {
    if (roomEditPending()) return;
    const value = spectrumInput(); if (!value) return;
    spectrumRunKey = impulseSelectionKey(value); spectrumIndex = 0;
    spectrum.start(structuredClone(value.pairs), structuredClone(value.analysis.bands), { heading: value.pair.receiverHeading * Math.PI / 180 });
    updateSpectrum(); return;
  }
  if (action === "spectrum-cancel") { spectrum.cancel(); return; }
  if (action === "shape-listener") {
    shapeHeight = selected().receiver.position.z;
    const input = document.querySelector("[data-shape-height]"); if (input) input.value = shapeHeight;
    updateModeShape(); return;
  }
  if (action === "modes-csv") {
    if (roomEditPending()) return;
    const { ceilingHz, modes, truncated } = currentModes(roomState.scene.room);
    const rows = [["ceiling_hz", "truncated", "index_x", "index_y", "index_z", "kind", "frequency_hz"],
      ...(modes.length ? modes.map(({ indices, kind, frequencyHz }) => [ceilingHz, truncated, ...indices, kind, frequencyHz]) : [[ceilingHz, truncated, "", "", "", "", ""]])];
    const csv = rows.map((row) => row.map((value) => '"' + String(value).replaceAll('"', '""') + '"').join(",")).join("\r\n");
    download("semio-acoustic-room-modes.csv", new Blob([csv], { type: "text/csv;charset=utf-8" }));
    return;
  }
  if (action === "reference-capture") {
    if (!roomEditPending()) changeReference(roomState.scene);
    return;
  }
  if (action === "reference-clear") {changeReference(null);return;}
  if (action === "reference-undo") {undoReference();return;}
  if (action === "audition-current" || action === "audition-reference") {
    auditionReference = action === "audition-reference" && !!referenceScene;
    referenceNotice = "";
    updateAudio(result(), true);
    render();
    return;
  }
  if (action === "arrival-export") {
    if (roomEditPending()) return;
    const pair = pairOf(result());
    if (pair) download("semio-acoustic-arrivals.csv", new Blob([arrivalCsv(pair, OCTAVE_BANDS)], { type: "text/csv;charset=utf-8" }));
    return;
  }
  if (action === "arrival-play") {
    if (arrivalsTransport.playing) {
      arrivalsTransport.pause();
      render();
      return;
    }
    playRevision++;
    preparingAudio = false;
    player.stop();
    try {
      await arrivalsTransport.play();
    } catch {
      message = t("audioError");
    }
    render();
    return;
  }
  if (action === "guide-step") {
    const targets={dimensions:['dimensions','[data-path="room.width"]'],surfaces:['surfaces','[data-select="surface"]'],source:[null,'[data-path="source.position.x"]'],listener:[null,'[data-path="receiver.position.x"]'],listen:[null,'[data-action="play"]']};
    const target=targets[button.dataset.step];if(!target)return;
    if(target[0]){const section=document.querySelector('[data-fold="'+target[0]+'"]');if(section)section.open=true}
    const control=document.querySelector(target[1]);control?.focus();control?.scrollIntoView({block:"nearest",inline:"nearest"});return;
  }
  if (action === "profile-band") {
    const index = Number(button.dataset.band);
    if (Number.isInteger(index) && index >= 0 && index < OCTAVE_BANDS.length) {
      markProfileBand(index);
      document.querySelector('[data-path="boundary.' + index + '"]')?.focus();
    }
    return;
  }
  if (action === "specular-start") {
    if (roomEditPending() || !specularAvailable()) return;
    const { source, receiver } = selected();
    specularRunKey = specularKey();
    specular.start(roomState.scene, source.id, receiver.id, specularOrder);
    return;
  }
  if (action === "specular-cancel") {
    specular.cancel();
    return;
  }
  if (action === "specular-csv") {
    if (roomEditPending()) return;
    const value = specular.value();
    if (value?.status === "complete" && specularRunKey === specularKey()) {
      download("semio-acoustic-specular.csv", new Blob([exportSpecularCsv(value.result)], { type: "text/csv;charset=utf-8" }));
    }
    return;
  }

  if (action === "coverage-receiver") {
    coverageHeight = selected().receiver.position.z;
    saveView();
    render();
    return;
  }
  if (action === "coverage-run") {
    if (roomEditPending()) return;
    coverageCell = 0;
    coverage.start(structuredClone(roomState.scene), selected().source.id, { height: coverageHeight, columns: coverageResolution, rows: coverageResolution });
    return;
  }
  if (action === "coverage-cancel") {
    coverage.cancel();
    return;
  }
  if (action === "coverage-export") {
    if (roomEditPending()) return;
    const result = coverage.current;
    if (result?.status === "done" && result.key === coverageKey()) download("semio-acoustic-coverage.csv", new Blob([coverageCsv(result)], { type: "text/csv;charset=utf-8" }));
    return;
  }

  if (action === "view-plan" || action === "view-3d") {
    view3d = action === "view-3d";
    render();
    return;
  }
  if (action === "zoom-in" || action === "zoom-out") {
    orbit.zoom = Math.max(0.5, Math.min(1.7, orbit.zoom * (action === "zoom-in" ? 1.15 : 1 / 1.15)));
    render();
    return;
  }
  if (action === "geometry-import" || action === "import-project" || action === "import-audio") {
    const kind = action === "geometry-import" ? "room-geometry" : action === "import-project" ? "project" : "audio";
    const input = document.querySelector(`[data-file="${kind}"]`);
    if (!input || (kind !== "audio" && roomEditPending())) return;
    if (kind === "room-geometry") {
      geometrySelection = { revision: roomState.revision, unit: geometryUnit === "auto" ? undefined : geometryUnit, upAxis: geometryUpAxis, mode: geometryImportMode };
    } else if (kind === "project") {
      projectSelectionRevision = roomState.revision;
    }
    input.click();
    return;
  }
  if (action === "export-listening") {
    if (roomEditPending() || !audioReference) return;
    const handoff = encodeListeningHandoff({ ...state, scene: roomState.scene }, audioReference);
    download("semio-acoustic-listening.json", new Blob([JSON.stringify(handoff, null, 2)], { type: "application/json" }));
    return;
  }
  if (action === "export-room" || action === "export" || action === "geometry-export") {
    if (roomEditPending()) return;
    const scene = roomState.scene;
    if (action === "geometry-export") {
      const unit = geometryUnit === "auto" ? "m" : geometryUnit;
      const output = geometryOutputs[geometryFormat];
      const filename = "semio-acoustic-room" + (unit === "m" ? "" : "-" + unit) + output.suffix;
      download(filename, new Blob([output.encode(scene, unit)], { type: output.mediaType }));
    } else if (action === "export-room") {
      download("semio-room.acoustic", new Blob([JSON.stringify(scene)], { type: "application/json" }));
    } else {
      const project = encodeProject({ ...state, scene });
      download("semio-acoustic.json", new Blob([JSON.stringify(project, null, 2)], { type: "application/json" }));
    }
    return;
  }
  if (action === "profile-undo") await history("undo");
  else if (action === "undo" || action === "redo") await history(action);
  else if (action === "paths") await change((s) => (s.showPaths = !s.showPaths));
  else if (action === "reset") {
    haltAudition();
    clipOffset = 0;
    mixes.current = { muted: [], solo: [] }; saveMix();
    await commit(createProject());
  } else if (action === "clear-audio") {
    audioLoad += 1;
    buffer = audioFileName = undefined;
    audioReference = pendingAudioReference = undefined;
    clipOffset = 0;
    haltAudition();
    message = "";
    render();
  } else if (action === "csv" || action === "analysis-json") {
    if (!roomEditPending()) analysisExport.start(roomState.scene, action === "analysis-json" ? "json" : "csv");
  } else if (action === "csv-download") {
    const report = analysisExport.current;
    if (report?.status === "done") downloadAnalysisReport(report);
  } else if (action === "csv-cancel") {
    analysisExport.cancel();
  } else if (action === "clip-stop") {
    clipOffset = 0;
    haltAudition();
    render();
  } else if (action === "play") {
    if (player.playing) {
      if (buffer) clipOffset = player.position() ?? clipOffset;
      haltAudition();
      render();
    } else {
      if (buffer && clipOffset >= buffer.duration) clipOffset = 0;
      await startAudition(clipOffset);
    }
  } else if (action === "wav") {
    if (wavExport) {
      wavExport.controller.abort();
      message = t("cancelled");
      render();
      return;
    }
    if (roomEditPending()) return;
    const auditioned = spectrumInput();
    if (!auditioned && state.mode !== "dry") return;
    const controller = new AbortController();
    const { signal } = controller;
    wavExport = { controller, key: wavSelectionKey(auditioned) };
    message = "";
    render();
    try {
      const file = await exportImpulseResponse(auditioned?.pairs, auditioned?.analysis.bands ?? [], { heading: ((auditioned?.pair.receiverHeading ?? 0) * Math.PI) / 180, mode: state.mode, signal });
      if (!signal.aborted) download("semio-impulse-response.wav", file);
    } catch {
      if (!signal.aborted) message = t("audioError");
    } finally {
      wavExport = undefined;
      render();
    }
  } else if (action.startsWith("add-")) {
    const kind = action.slice(4),
      list = kind === "source" ? "sources" : "receivers";
    await change((s) => {
      if (s.scene[list].length >= MAX_POINTS) return;
      const position = newPointPosition(s.scene);
      if (!position) return;
      const o = structuredClone(s.scene[list][s[kind]]);
      o.id = crypto.randomUUID();
      o.position = position;
      if (kind === "receiver") o.heading = 0;
      else { o.heading = 0; o.directivity = "omni"; }
      s.scene[list].push(o);
      s[kind] = s.scene[list].length - 1;
    });
  } else if (action.startsWith("remove-")) {
    const kind = action.slice(7),
      list = kind === "source" ? "sources" : "receivers";
    await change((s) => {
      if (s.scene[list].length > 1) {
        s.scene[list].splice(s[kind], 1);
        s[kind] = Math.max(0, s[kind] - 1);
      }
    });
  }
});
document.addEventListener("focusin", (event) => {
  const element = event.target, strip = element.closest?.(".actions, .tabs, .coverage-controls");
  if (!strip || strip.scrollWidth <= strip.clientWidth) return;
  const item = element.getBoundingClientRect(), bounds = strip.getBoundingClientRect();
  if (item.left < bounds.left) strip.scrollLeft += item.left - bounds.left - 2;
  else if (item.right > bounds.right) strip.scrollLeft += item.right - bounds.right + 2;
});
document.addEventListener("focusin", (event) => {
  const path = event.target.dataset?.path;
  if (path?.startsWith("boundary.")) {
    const index = Number(path.slice(9));
    if (Number.isInteger(index) && index >= 0 && index < OCTAVE_BANDS.length) markProfileBand(index);
  }
});
document.addEventListener("input", (event) => {
  const input = event.target;
  if (input.matches("[data-spectrum-inspect]")) { inspectSpectrum(input); return; }
  if (input.matches("[data-decay-position]")) {updateDecayPosition(Number(input.value));return;}
  if (input.matches("[data-arrival-seek]")) {
    void arrivalsTransport.seek(Number(input.value)).catch(() => {
      message = t("audioError");
      render();
    });
    return;
  }
  if (buffer && input.matches("[data-clip-position]")) {
    setClipTime(input, Number(input.value));
    return;
  }
  if (input.dataset.path !== "volume") return;
  const volume = Number(input.value);
  player.setVolume(volume);
  const indicator = input.closest("label")?.querySelector("b");
  if (indicator) indicator.textContent = Math.round(volume * 100) + "%";
});
document.addEventListener("cancel", (e) => {
  if (e.target?.dataset?.file === "room-geometry") { geometrySelection = undefined; projectLoad += 1; }
  if (e.target?.dataset?.file === "project") projectSelectionRevision = undefined;
});

document.addEventListener("change", async (e) => {
  const el = e.target;
  if (el.matches("[data-geometry-units]")) {
    if (el.value === "auto" || Object.hasOwn(STL_LENGTH_UNITS, el.value)) geometryUnit = el.value;
    return;
  }
  if (el.matches("[data-geometry-up-axis]")) {
    if (el.value === "z" || el.value === "y") geometryUpAxis = el.value;
    return;
  }
  if (el.matches("[data-geometry-import-mode]")) {
    if (el.value === "fit" || el.value === "replace") geometryImportMode = el.value;
    return;
  }
  if (el.matches("[data-geometry-format]")) {
    if (Object.hasOwn(geometryOutputs, el.value)) geometryFormat = el.value;
    return;
  }
  if (buffer && el.matches("[data-clip-position]")) {
    clipOffset = Number(el.value);
    if (player.playing && clipOffset < buffer.duration) await startAudition(clipOffset,{preserveControls:true});
    else {
      if (player.playing) haltAudition();
      syncClipPlayback();
    }
    return;
  }
  if (buffer && el.matches("[data-clip-loop]")) {
    clipLoop = el.checked;
    if (player.playing) {
      const position = player.position() ?? clipOffset;
      clipOffset = position < buffer.duration ? position : 0;
      await startAudition(clipOffset,{preserveControls:true});
    }
    return;
  }
  if (el.matches("[data-language-select]")) {
    if (!supportedLanguage(el.value)) return;
    language = el.value;
    try {
      localStorage.setItem("semio-acoustic-language", language);
    } catch {
      roomNotice = t("unsaved");
    }
    render();
    return;
  }
  if (el.dataset.preset && el.value) {
    const value = el.value;
    if (el.dataset.preset === "material" && materials[value])
      await change((s) => {
        s.scene.room.boundaries[s.surface] = [...materials[value]];
      });
    else if (el.dataset.preset === "room" && presets[value])
      await change((s) => {
        const preset = presets[value],
          room = s.scene.room;
        const previousSize = [room.width, room.depth, room.height];
        [room.width, room.depth, room.height] = preset.size;
        for (const surface of Object.keys(room.boundaries)) room.boundaries[surface] = [...materials[preset.material]];
        for (const o of [...s.scene.sources, ...s.scene.receivers]) for (const [index, axis] of ["x", "y", "z"].entries()) o.position[axis] = Math.min(preset.size[index], (o.position[axis] / previousSize[index]) * preset.size[index]);
      });
    return;
  }
  if (el.matches("[data-air-absorption]")) {
    await change((s) => { s.scene.room.airAbsorption = el.checked; });
    return;
  }
  if (el.matches("[data-shape-height]")) {
    const value = Number(el.value);
    if (el.value !== "" && Number.isFinite(value) && value >= 0 && value <= state.scene.room.height) shapeHeight = value;
    el.value = shapeHeight ?? selected().receiver.position.z;
    updateModeShape(); return;
  }
  if (el.matches("[data-mode-id]")) { inspectMode(el); return; }
  if (el.matches("[data-mode-ceiling]")) {
    const value = Number(el.value);
    if (Number.isInteger(value) && value >= 50 && value <= 500) modesCeiling = value;
    render();
    return;
  }
  if (el.matches("[data-specular-order]")) {const value=Number(el.value);if(Number.isInteger(value)&&value>=2&&value<=40)specularOrder=value;render();return;}
  if (el.matches("[data-coverage-height]")) {
    const value = Number(el.value);
    if (Number.isFinite(value) && value >= 0 && value <= state.scene.room.height) {
      coverageHeight = value;
      saveView();
    }
    render();
    return;
  }
  if (el.dataset.select === "coverageResolution") {
    const value = Number(el.value);
    if ([8, 12, 20, 32].includes(value)) {
      coverageResolution = value;
      coverageCell = 0;
      saveView();
    }
    render();
    return;
  }
  if (el.dataset.select === "coverageMetric") {
    coverageMetric = el.value;
    saveView();
    updateCoverage();
    return;
  }
  if (el.dataset.select === "sourceDirectivity") {
    if (!["omni", "cardioid"].includes(el.value)) return;
    await change((s) => { s.scene.sources[s.source].directivity = el.value; });
    return;
  }
  if (el.dataset.select === "monitor") {
    const value = el.value === "broadband" ? null : Number(el.value);
    if (value !== null && !OCTAVE_BANDS.includes(value)) return;
    monitorBand = el.value;
    player.setMonitor(value);
    return;
  }
  if (el.dataset.select === "audioScope") {
    audioScope = el.value;
    updateAudio(result(), true);
    render();
    return;
  }
  if (el.matches("[data-decay-overlay]")) {decayOverlay=el.checked;render();return;}
  if (el.dataset.select === "decayBand") {
    decayBand = el.value;
    render();
    return;
  }
  if (el.dataset.select === "path") {
    selectedPath = el.value;
    render();
    return;
  }
  if (el.dataset.select) {
    if (el.dataset.select === "signal") {
      audioLoad += 1;
      buffer = audioFileName = undefined;
      audioReference = pendingAudioReference = undefined;
      clipOffset = 0;
      haltAudition();
    }
    await change((s) => (s[el.dataset.select] = ["source", "receiver"].includes(el.dataset.select) ? Number(el.value) : el.value));
    return;
  }
  if (el.dataset.path) {
    const value = Number(el.value);
    if (!Number.isFinite(value) || !el.checkValidity()) {
      render();
      return;
    }
    await change((s) => {
      const path = el.dataset.path.split(".");
      if (path[0] === "room") {
        s.scene.room[path[1]] = value;
        const axis = { width: "x", depth: "y", height: "z" }[path[1]];
        if (axis) for (const o of [...s.scene.sources, ...s.scene.receivers]) o.position[axis] = Math.min(o.position[axis], value);
      } else if (path[0] === "boundary") s.scene.room.boundaries[s.surface][Number(path[1])] = value;
      else if (path[0] === "source" || path[0] === "receiver") {
        const o = s.scene[path[0] === "source" ? "sources" : "receivers"][s[path[0]]];
        if (path[1] === "position") o.position[path[2]] = value;
        else o[path[1]] = value;
      } else s[path[0]] = value;
    });
    return;
  }
  const geometryImport = el.dataset.file === "room-geometry";
  if ((geometryImport || el.dataset.file === "project") && el.files[0]) {
    const file = el.files[0];
    el.value = "";
    const selection = geometrySelection;
    if (geometryImport) {
      geometrySelection = undefined;
      if (!selection) return;
    }
    const expectedRevision = geometryImport ? selection.revision : (projectSelectionRevision ?? roomState.revision);
    if (!geometryImport) projectSelectionRevision = undefined;
    const current = ++projectLoad;
    try {
      let input;
      if (geometryImport) {
        const extension = file.name.split(".").pop().toLowerCase();
        if (!Object.hasOwn(geometryInputs, extension)) throw Error();
        input = geometryInputs[extension];
      }
      if (file.size > (input?.maximumBytes ?? MAX_PROJECT_FILE_BYTES)) throw Error();
      const bytes = await file.arrayBuffer();
      const restored = input ? { project: createProject(input.decode(bytes, selection.unit, selection.upAxis)), audio: null } : decodeListeningFile(bytes);
      const project = restored.project;
      if (current !== projectLoad) return;
      const operation = projectCommit.catch(() => {}).then(async () => {
        if (current !== projectLoad) return false;
        if (expectedRevision !== roomState.revision || roomEditPending()) {
          roomNotice = t(geometryImport ? "roomConflict" : "projectImportChanged");
          return false;
        }
        if (geometryImport && selection.mode === "fit") {
          const { width, depth, height } = project.scene.room;
          return applyRoomEvent({ kind: "room.edited", event: { revision: expectedRevision + 1, change: { type: "fitEnvelope", width, depth, height } } });
        }
        return commit(project, { imported: true });
      });
      projectCommit = operation;
      const accepted = await operation;
      if (current !== projectLoad) return;
      if (accepted) {
        if (!geometryImport) {
          audioLoad += 1;
          haltAudition();
          buffer = audioFileName = audioReference = undefined;
          pendingAudioReference = restored.audio ?? undefined;
          clipOffset = 0;
          message = "";
        }
        updateAudio(result(), true);
        const imported = t(geometryImport ? "geometrySaved" : "saved");
        roomNotice = roomState.durable ? imported : imported + " " + t("unsaved");
      }
    } catch {
      if (current !== projectLoad) return;
      roomNotice = t(geometryImport ? "geometryInvalid" : "invalid");
    }
    render();
    return;
  }
  if (el.dataset.file === "audio" && el.files[0]) {
    const file = el.files[0];
    el.value = "";
    const current = ++audioLoad;
    try {
      if (pendingAudioReference && !matchesListeningFile(pendingAudioReference, file)) {
        message = t("handoffMismatch");
        render();
        return;
      }
      const decoded = await player.decode(file);
      if (current !== audioLoad) return;
      haltAudition();
      clipOffset = 0;
      buffer = decoded;
      audioFileName = file.name;
      audioReference = { name: file.name, size: file.size };
      pendingAudioReference = undefined;
      message = t("uploaded");
    } catch {
      if (current !== audioLoad) return;
      message = t("audioError");
    }
    render();
  }
});
let drag = null,
  gesturePointer = null,
  orbitStart = null;
const planDragThreshold = 4;
function movePointer(event) {
  const { clientX, clientY, collection, index, before, moved } = drag;
  if (!moved && Math.hypot(event.clientX - clientX, event.clientY - clientY) < planDragThreshold) return;
  const svg = document.querySelector(".plan-wrap svg");
  const matrix = svg?.getScreenCTM();
  if (!matrix) return;
  const inverse = matrix.inverse();
  const point = svg.createSVGPoint();
  point.x = clientX;
  point.y = clientY;
  const origin = point.matrixTransform(inverse);
  point.x = event.clientX;
  point.y = event.clientY;
  const at = point.matrixTransform(inverse);
  const position = state.scene[collection][index].position;
  const start = before.scene[collection][index].position;
  const { width, depth } = before.scene.room;
  const x = Math.max(0, Math.min(width, start.x + (at.x - origin.x) * width / 480));
  const y = Math.max(0, Math.min(depth, start.y - (at.y - origin.y) * depth / 250));
  if (!Number.isFinite(x) || !Number.isFinite(y) || (x === position.x && y === position.y)) return;
  drag.moved = true;
  position.x = x;
  position.y = y;
  updateAudio(render());
}
document.addEventListener("click", (e) => {
  const cell = e.target.closest("[data-coverage-cell]");
  if (cell) {
    coverageCell = Number(cell.dataset.coverageCell);
    updateCoverage();
    document.querySelector("[data-coverage-grid]")?.focus();
  }
});
document.addEventListener("toggle", (event) => {
  const details = event.target;
  if (!details.matches?.("[data-mode-shape]") || !details.isConnected || shapeOpen === details.open) return;
  shapeOpen = details.open;
  if (shapeOpen) updateModeShape();
}, true);
document.addEventListener("click", (event) => {
  const cell = event.target.closest?.("[data-shape-index]"), data = shapeCache?.result;
  if (!cell || !data) return;
  const index = Number(cell.dataset.shapeIndex); shapeColumn = index % data.columns; shapeRow = Math.floor(index / data.columns);
  updateShapePoint(); document.querySelector("[data-shape-grid]")?.focus();
});
document.addEventListener("keydown", (event) => {
  const input = event.target;
  if (!input.matches('[data-select="monitor"], [data-select="sourceDirectivity"]')) return;
  const change = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[event.key];
  let index = input.selectedIndex;
  if (change) index = Math.max(0, Math.min(input.options.length - 1, index + change));
  else if (event.key === "Home") index = 0;
  else if (event.key === "End") index = input.options.length - 1;
  else return;
  event.preventDefault();
  if (index !== input.selectedIndex) { input.selectedIndex = index; input.dispatchEvent(new Event("change", { bubbles: true })); }
});
document.addEventListener("keydown", (event) => {
  if (!event.target.matches("[data-shape-grid]")) return;
  const delta = { ArrowLeft: [-1,0], ArrowRight: [1,0], ArrowUp: [0,1], ArrowDown: [0,-1] }[event.key], data = shapeCache?.result;
  if (!delta || !data) return;
  event.preventDefault(); shapeColumn = Math.max(0, Math.min(data.columns - 1, shapeColumn + delta[0])); shapeRow = Math.max(0, Math.min(data.rows - 1, shapeRow + delta[1]));
  updateShapePoint();
});
document.addEventListener("keydown", (e) => {
  if (!e.target.matches("[data-coverage-grid]")) return;
  const grid = coverage.current?.grid;
  if (!grid) return;
  const delta = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[e.key];
  if (!delta) return;
  const row = Math.floor(coverageCell / grid.columns),
    col = coverageCell % grid.columns;
  coverageCell = Math.max(0, Math.min(grid.rows - 1, row + delta[1])) * grid.columns + Math.max(0, Math.min(grid.columns - 1, col + delta[0]));
  e.preventDefault();
  updateCoverage();
});
document.addEventListener("keydown", (e) => {
  if (!e.target.matches("[data-preview-point]") || !["Enter", " "].includes(e.key)) return;
  e.preventDefault();
  void selectPreviewPoint(e.target);
});
document.addEventListener("keydown", (e) => {
  if (!e.target.matches("[data-orbit]")) return;
  if (e.key === "ArrowLeft") orbit.yaw -= 0.1;
  else if (e.key === "ArrowRight") orbit.yaw += 0.1;
  else if (e.key === "ArrowUp") orbit.pitch = Math.min(1.3, orbit.pitch + 0.1);
  else if (e.key === "ArrowDown") orbit.pitch = Math.max(0.1, orbit.pitch - 0.1);
  else if (e.key === "+" || e.key === "=") orbit.zoom = Math.min(1.7, orbit.zoom * 1.15);
  else if (e.key === "-") orbit.zoom = Math.max(0.5, orbit.zoom / 1.15);
  else return;
  e.preventDefault();
  render();
  document.querySelector("[data-orbit]")?.focus();
});
function releaseGesture() {
  const pointer=gesturePointer, root=document.querySelector("#app");
  gesturePointer=null;
  if(pointer!==null && root?.hasPointerCapture?.(pointer))root.releasePointerCapture(pointer);
}
function cancelGesture() {
  if(gesturePointer===null)return;
  const previous=drag, previousOrbit=orbitStart;
  drag=null;orbitDrag=null;orbitStart=null;
  releaseGesture();
  if(previous?.moved){state=previous.before;updateAudio(render())}
  else if(previousOrbit){orbit=previousOrbit;render()}
  if(roomSyncQueued)void receiveRoom();
}
document.addEventListener("keydown",e=>{if(e.key==="Escape"&&gesturePointer!==null){e.preventDefault();cancelGesture()}});
document.addEventListener("pointerdown", (e) => {
  if(gesturePointer!==null||(e.pointerType==="mouse"&&e.button!==0)||e.target.closest("[data-preview-point]"))return;
  const target=e.target.closest("[data-drag]"), orbitTarget=e.target.closest("[data-orbit]");
  if(orbitTarget){orbitStart={...orbit};orbitDrag={x:e.clientX,y:e.clientY}}
  else if(target&&!roomPending){
    const kind = target.dataset.drag;
    drag = {
      clientX: e.clientX, clientY: e.clientY, collection: kind === "source" ? "sources" : "receivers",
      index: state[kind], before: structuredClone(state), moved: false,
    };
  }
  else return;
  gesturePointer=e.pointerId;
  try{document.querySelector("#app").setPointerCapture(e.pointerId)}catch{}
  e.preventDefault();
});
document.addEventListener("pointermove", (e) => {
  if(e.pointerId!==gesturePointer)return;
  if(orbitDrag){orbit.yaw+=(e.clientX-orbitDrag.x)*.01;orbit.pitch=Math.max(.1,Math.min(1.3,orbit.pitch+(e.clientY-orbitDrag.y)*.01));orbitDrag={x:e.clientX,y:e.clientY};render();return}
  if(drag)movePointer(e);
});
document.addEventListener("pointerup", (e) => {
  if(e.pointerId!==gesturePointer)return;
  if(orbitDrag){orbitDrag=null;orbitStart=null;releaseGesture();return}
  if(!drag){releaseGesture();return}
  movePointer(e);
  const completed = drag;
  drag = null;
  releaseGesture();
  if (!completed.moved) {
    if (roomSyncQueued) void receiveRoom();
    return;
  }
  const next = state;
  state = completed.before;
  void commit(next).then(accepted => {
    if (!accepted) updateAudio(result());
  }).finally(() => { if (roomSyncQueued) void receiveRoom(); });
});
document.addEventListener("pointercancel", e=>{if(e.pointerId===gesturePointer)cancelGesture()});
document.addEventListener("lostpointercapture", e=>{if(e.pointerId===gesturePointer&&e.target===document.querySelector("#app"))cancelGesture()});
globalThis.addEventListener?.("blur",()=>cancelGesture());
roomUpdates?.addEventListener("message", () => { void receiveRoom(); });
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "visible") void receiveRoom();
});
globalThis.addEventListener?.("storage", (event) => {
  if (event.key === roomNotificationKey) void receiveRoom();
});

render();
void receiveRoom(false);
