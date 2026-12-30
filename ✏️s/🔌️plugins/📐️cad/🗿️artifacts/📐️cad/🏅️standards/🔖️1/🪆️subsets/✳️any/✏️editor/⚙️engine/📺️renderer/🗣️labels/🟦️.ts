/** 🗣️ English and German wording of the CAD REPL panes, registered with the UI translation port (no default language). */

import { resolveLocalizedLabel, type LabelLocale, type LabelTerminology, type LocalizedLabel } from "@semio-tech/s-spatial-kernel-ts/geometry/localized-label";
import { UI_WINDOW_SEARCH, reactHostPort, registerUiTranslationBundles, useLabel, useLabelFormatter, useUiTerminology, useUiTranslation } from "@semio-tech/ui-react";

const row = (normal: string) => ({ label: { normal, beginner: normal } });

const cadReplLabel = registerUiTranslationBundles({
  en: {
    translation: {
      cad: {
        repl: {
          clear: row("Clear"), clearField: row("Clear {{field}}"), attributes: row("Attributes"), enabled: row("Enabled"), stats: row("Stats"), model: row("Model"), properties: row("Properties"), selected: row("{{count}} selected"), selection: row("Selection"),
          editor: row("Editor"), modelDefinition: row("Model definition"), transferFrom: row("Transfer from"), transferTo: row("Transfer to"), showPrimitives: row("Show primitives"), filterPrimitives: row("Filter primitives"),
          showTypologies: row("Show typologies"), selectionTypologies: row("Selection typologies"), lastResponse: row("Last response"), selectIncoming: row("Select incoming transformation…"), selectOutgoing: row("Select outgoing transformation…"),
          showAllPrimitives: row("Show all primitives"), filterAllPrimitives: row("Filter all primitives"), showAllTypologies: row("Show all typologies"), selectAllTypologies: row("Select all typologies"),
          interactionInput: row("Interaction input"), step: row("Step: {{state}}"), responseOk: row("OK"), responseError: row("Error"), responseErrors: row("Error ({{count}})"),
          severityInfo: row("Info"), severityWarning: row("Warning"), severityError: row("Error"),
          interactionWord: row("Interaction"), stateWord: row("state"), revisionWord: row("rev"), noInteraction: row("No interaction selected"),
          objectOne: row("{{count}} object"), objectOther: row("{{count}} objects"), kindOne: row("{{count}} kind"), kindOther: row("{{count}} kinds"), toolOne: row("{{count}} tool"), toolOther: row("{{count}} tools"),
          attributeOne: row("{{count}} attribute"), attributeOther: row("{{count}} attributes"), propertyOne: row("{{count}} property"), propertyOther: row("{{count}} properties"), statOne: row("{{count}} stat"), statOther: row("{{count}} stats"),
          selectToEditAttributes: row("Select a primitive or object to edit attributes for {{modelDefinition}}."), noAttributeDefinitions: row("No attribute definitions for {{kind}} on this model definition."), objectWord: row("object"),
          primitiveKind: { anchor: row("anchor"), vertex: row("vertex"), edge: row("edge"), wire: row("wire"), face: row("face"), shell: row("shell"), solid: row("solid"), geometry: row("geometry"), object: row("object"), attribute: row("attribute") },
        },
      },
    },
  },
  de: {
    translation: {
      cad: {
        repl: {
          clear: row("Leeren"), clearField: row("{{field}} leeren"), attributes: row("Attribute"), enabled: row("Aktiviert"), stats: row("Kennzahlen"), model: row("Modell"), properties: row("Eigenschaften"), selected: row("{{count}} ausgewählt"), selection: row("Auswahl"),
          editor: row("Editor"), modelDefinition: row("Modelldefinition"), transferFrom: row("Übertragen von"), transferTo: row("Übertragen nach"), showPrimitives: row("Primitive anzeigen"), filterPrimitives: row("Primitive filtern"),
          showTypologies: row("Typologien anzeigen"), selectionTypologies: row("Auswahltypologien"), lastResponse: row("Letzte Antwort"), selectIncoming: row("Eingehende Transformation wählen…"), selectOutgoing: row("Ausgehende Transformation wählen…"),
          showAllPrimitives: row("Alle Primitive anzeigen"), filterAllPrimitives: row("Alle Primitive filtern"), showAllTypologies: row("Alle Typologien anzeigen"), selectAllTypologies: row("Alle Typologien auswählen"),
          interactionInput: row("Interaktionseingabe"), step: row("Schritt: {{state}}"), responseOk: row("OK"), responseError: row("Fehler"), responseErrors: row("Fehler ({{count}})"),
          severityInfo: row("Info"), severityWarning: row("Warnung"), severityError: row("Fehler"),
          interactionWord: row("Interaktion"), stateWord: row("Zustand"), revisionWord: row("Rev."), noInteraction: row("Keine Interaktion ausgewählt"),
          objectOne: row("{{count}} Objekt"), objectOther: row("{{count}} Objekte"), kindOne: row("{{count}} Art"), kindOther: row("{{count}} Arten"), toolOne: row("{{count}} Werkzeug"), toolOther: row("{{count}} Werkzeuge"),
          attributeOne: row("{{count}} Attribut"), attributeOther: row("{{count}} Attribute"), propertyOne: row("{{count}} Eigenschaft"), propertyOther: row("{{count}} Eigenschaften"), statOne: row("{{count}} Kennzahl"), statOther: row("{{count}} Kennzahlen"),
          selectToEditAttributes: row("Wähle einen Grundkörper oder ein Objekt, um Attribute für {{modelDefinition}} zu bearbeiten."), noAttributeDefinitions: row("Keine Attributdefinitionen für {{kind}} in dieser Modelldefinition."), objectWord: row("Objekt"),
          primitiveKind: { anchor: row("Anker"), vertex: row("Eckpunkt"), edge: row("Kante"), wire: row("Kantenzug"), face: row("Fläche"), shell: row("Schale"), solid: row("Volumenkörper"), geometry: row("Geometrie"), object: row("Objekt"), attribute: row("Attribut") },
        },
      },
    },
  },
});

/** 🏷️ Every REPL label in the viewer's language; call once at the top of a component. */
export function useCadReplLabels() {
  const clearField = useLabelFormatter(cadReplLabel("cad.repl.clearField"));
  const selected = useLabelFormatter(cadReplLabel("cad.repl.selected"));
  const step = useLabelFormatter(cadReplLabel("cad.repl.step"));
  const responseErrors = useLabelFormatter(cadReplLabel("cad.repl.responseErrors"));
  const noun = {
    object: [useLabelFormatter(cadReplLabel("cad.repl.objectOne")), useLabelFormatter(cadReplLabel("cad.repl.objectOther"))],
    kind: [useLabelFormatter(cadReplLabel("cad.repl.kindOne")), useLabelFormatter(cadReplLabel("cad.repl.kindOther"))],
    tool: [useLabelFormatter(cadReplLabel("cad.repl.toolOne")), useLabelFormatter(cadReplLabel("cad.repl.toolOther"))],
    attribute: [useLabelFormatter(cadReplLabel("cad.repl.attributeOne")), useLabelFormatter(cadReplLabel("cad.repl.attributeOther"))],
    property: [useLabelFormatter(cadReplLabel("cad.repl.propertyOne")), useLabelFormatter(cadReplLabel("cad.repl.propertyOther"))],
    stat: [useLabelFormatter(cadReplLabel("cad.repl.statOne")), useLabelFormatter(cadReplLabel("cad.repl.statOther"))],
  } as const;
  const selectToEditAttributes = useLabelFormatter(cadReplLabel("cad.repl.selectToEditAttributes"));
  const noAttributeDefinitions = useLabelFormatter(cadReplLabel("cad.repl.noAttributeDefinitions"));
  const primitiveKind = {
    anchor: useLabel(cadReplLabel("cad.repl.primitiveKind.anchor")), vertex: useLabel(cadReplLabel("cad.repl.primitiveKind.vertex")), edge: useLabel(cadReplLabel("cad.repl.primitiveKind.edge")), wire: useLabel(cadReplLabel("cad.repl.primitiveKind.wire")),
    face: useLabel(cadReplLabel("cad.repl.primitiveKind.face")), shell: useLabel(cadReplLabel("cad.repl.primitiveKind.shell")), solid: useLabel(cadReplLabel("cad.repl.primitiveKind.solid")), geometry: useLabel(cadReplLabel("cad.repl.primitiveKind.geometry")),
    object: useLabel(cadReplLabel("cad.repl.primitiveKind.object")), attribute: useLabel(cadReplLabel("cad.repl.primitiveKind.attribute")),
  } as const;
  return {
    clear: useLabel(cadReplLabel("cad.repl.clear")),
    clearField: (field: string) => clearField({ field }),
    attributes: useLabel(cadReplLabel("cad.repl.attributes")),
    enabled: useLabel(cadReplLabel("cad.repl.enabled")),
    stats: useLabel(cadReplLabel("cad.repl.stats")),
    model: useLabel(cadReplLabel("cad.repl.model")),
    properties: useLabel(cadReplLabel("cad.repl.properties")),
    selection: useLabel(cadReplLabel("cad.repl.selection")),
    selected: (count: number) => selected({ count }),
    editor: useLabel(cadReplLabel("cad.repl.editor")),
    action: useLabel(UI_WINDOW_SEARCH.action),
    actionActive: useLabel(UI_WINDOW_SEARCH.actionActive),
    suggestions: useLabel(UI_WINDOW_SEARCH.suggestions),
    noMatches: useLabel(UI_WINDOW_SEARCH.noMatches),
    modelDefinition: useLabel(cadReplLabel("cad.repl.modelDefinition")),
    transferFrom: useLabel(cadReplLabel("cad.repl.transferFrom")),
    transferTo: useLabel(cadReplLabel("cad.repl.transferTo")),
    showPrimitives: useLabel(cadReplLabel("cad.repl.showPrimitives")),
    filterPrimitives: useLabel(cadReplLabel("cad.repl.filterPrimitives")),
    showTypologies: useLabel(cadReplLabel("cad.repl.showTypologies")),
    selectionTypologies: useLabel(cadReplLabel("cad.repl.selectionTypologies")),
    lastResponse: useLabel(cadReplLabel("cad.repl.lastResponse")),
    selectIncoming: useLabel(cadReplLabel("cad.repl.selectIncoming")),
    selectOutgoing: useLabel(cadReplLabel("cad.repl.selectOutgoing")),
    showAllPrimitives: useLabel(cadReplLabel("cad.repl.showAllPrimitives")),
    filterAllPrimitives: useLabel(cadReplLabel("cad.repl.filterAllPrimitives")),
    showAllTypologies: useLabel(cadReplLabel("cad.repl.showAllTypologies")),
    selectAllTypologies: useLabel(cadReplLabel("cad.repl.selectAllTypologies")),
    interactionInput: useLabel(cadReplLabel("cad.repl.interactionInput")),
    step: (state: string) => step({ state }),
    responseOk: useLabel(cadReplLabel("cad.repl.responseOk")),
    responseError: useLabel(cadReplLabel("cad.repl.responseError")),
    responseErrors: (count: number) => responseErrors({ count }),
    interactionWord: useLabel(cadReplLabel("cad.repl.interactionWord")),
    stateWord: useLabel(cadReplLabel("cad.repl.stateWord")),
    revisionWord: useLabel(cadReplLabel("cad.repl.revisionWord")),
    noInteraction: useLabel(cadReplLabel("cad.repl.noInteraction")),
    objectWord: useLabel(cadReplLabel("cad.repl.objectWord")),
    count: (word: keyof typeof noun, count: number) => noun[word][count === 1 ? 0 : 1]({ count }),
    selectToEditAttributes: (modelDefinition: string) => selectToEditAttributes({ modelDefinition }),
    noAttributeDefinitions: (kind: string) => noAttributeDefinitions({ kind }),
    primitiveKind: (kind: string) => (primitiveKind as Readonly<Record<string, string>>)[kind] ?? kind,
    severity: { info: useLabel(cadReplLabel("cad.repl.severityInfo")), warning: useLabel(cadReplLabel("cad.repl.severityWarning")), error: useLabel(cadReplLabel("cad.repl.severityError")) },
  };
}

/** 🗣️ The viewer-language words the REPL engagement builders place in their specs; call once at the top of a component. */
export type CadReplEngagementText = {
  readonly resolve: (label: LocalizedLabel) => string;
  readonly interactionInput: string;
  readonly step: (state: string) => string;
  readonly selected: (count: number) => string;
  readonly responseOk: string;
  readonly responseError: string;
  readonly responseErrors: (count: number) => string;
};

/** 🗣️ Resolves model-definition asset text (typology, action, stat, attribute and interaction labels) in the viewer's terminology and language; call once at the top of a component. A shell with no chosen language answers with the language-independent native English name, never with a default language of its own. The function is stable until terminology or language change. */
export function useCadLabelText(): (label: LocalizedLabel) => string {
  const { i18n } = useUiTranslation();
  const { terminology } = useUiTerminology();
  const language = i18n.resolvedLanguage;
  const locale = language === "en" || language === "de" ? language : null;
  const row = terminology === "reuse" ? "reuse" : "native";
  return reactHostPort.useCallback((label: LocalizedLabel) => (locale === null ? label.native.en : resolveLocalizedLabel(label, row, locale)), [locale, row]);
}

/** 🌐️ The viewer's terminology and language for formatting live values; without a chosen language the language-independent native English, like {@link useCadLabelText}. */
export function useCadLabelAxes(): { readonly terminology: LabelTerminology; readonly locale: LabelLocale } {
  const { i18n } = useUiTranslation();
  const { terminology } = useUiTerminology();
  const language = i18n.resolvedLanguage;
  const chosen = language === "en" || language === "de" ? language : null;
  return { terminology: chosen !== null && terminology === "reuse" ? "reuse" : "native", locale: chosen ?? "en" };
}

/** 🗣️ {@link CadReplEngagementText} in the viewer's terminology and language; stable until either changes. */
export function useCadReplEngagementText(): CadReplEngagementText {
  const resolve = useCadLabelText();
  const step = useLabelFormatter(cadReplLabel("cad.repl.step"));
  const selected = useLabelFormatter(cadReplLabel("cad.repl.selected"));
  const responseErrors = useLabelFormatter(cadReplLabel("cad.repl.responseErrors"));
  const interactionInput = useLabel(cadReplLabel("cad.repl.interactionInput"));
  const responseOk = useLabel(cadReplLabel("cad.repl.responseOk"));
  const responseError = useLabel(cadReplLabel("cad.repl.responseError"));
  return reactHostPort.useMemo(
    () => ({ resolve, interactionInput, responseOk, responseError, step: (state: string) => step({ state }), selected: (count: number) => selected({ count }), responseErrors: (count: number) => responseErrors({ count }) }),
    [resolve, interactionInput, responseOk, responseError, step, selected, responseErrors],
  );
}
