/** 📢️ Everything an SVG import cannot represent is counted by kind and told to the person, never dropped silently. */
export const SVG_DROPPED_LABELS={
  "clip-path":{en:"clipping paths",de:"Beschneidungspfade"},
  mask:{en:"masks",de:"Masken"},
  filter:{en:"filters",de:"Filter"},
  pattern:{en:"pattern fills",de:"Musterfüllungen"},
  marker:{en:"arrowheads and markers",de:"Pfeilspitzen und Markierungen"},
  "radial-gradient":{en:"radial gradients",de:"radiale Verläufe"},
  gradient:{en:"gradient settings",de:"Verlaufseinstellungen"},
  "text-formatting":{en:"text formatting",de:"Textformatierungen"},
  font:{en:"fonts",de:"Schriftarten"},
  image:{en:"images that are not embedded PNG",de:"Bilder, die nicht als PNG eingebettet sind"},
  "external-reference":{en:"external files",de:"externe Dateien"},
  reference:{en:"broken references",de:"ungültige Verweise"},
  element:{en:"unsupported elements",de:"nicht unterstützte Elemente"},
  "invalid-geometry":{en:"invalid shapes",de:"ungültige Formen"},
  style:{en:"unsupported styles",de:"nicht unterstützte Stile"},
  animation:{en:"animations",de:"Animationen"},
} as const;
export type SvgDroppedKind=keyof typeof SVG_DROPPED_LABELS;
export type SvgDropped=Partial<Record<SvgDroppedKind,number>>;
/** 📣️ One sentence with a count per kind, in the order of the kind table; empty when nothing was dropped. */
export function svgImportNotice(dropped:SvgDropped,locale:"en"|"de"):string {
  const parts=(Object.keys(SVG_DROPPED_LABELS) as SvgDroppedKind[]).filter(kind=>dropped[kind]).map(kind=>`${SVG_DROPPED_LABELS[kind][locale]} ×${dropped[kind]}`);
  return parts.length?`${locale==="de"?"Nicht aus dem SVG übernommen":"Not imported from the SVG"}: ${parts.join(", ")}.`:"";
}
