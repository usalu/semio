/** 📢️ Everything a PDF page holds that the drawing does not, counted by kind and told to the person in both languages; twin of `🦀️.rs`. */
export const PDF_DROPPED_LABELS={
  "annotation":{en:["annotation","annotations"],de:["Anmerkung","Anmerkungen"]},
  "soft-mask":{en:["soft mask","soft masks"],de:["weiche Maske","weiche Masken"]},
  "blend-mode":{en:["unknown blend mode","unknown blend modes"],de:["unbekannter Mischmodus","unbekannte Mischmodi"]},
  "overprint":{en:["overprint setting","overprint settings"],de:["Überdrucken-Einstellung","Überdrucken-Einstellungen"]},
  "knockout":{en:["knockout group","knockout groups"],de:["Aussparungsgruppe","Aussparungsgruppen"]},
  "tiling-pattern":{en:["tiling pattern","tiling patterns"],de:["Kachelmuster","Kachelmuster"]},
  "mesh-shading":{en:["function or mesh shading","function and mesh shadings"],de:["Funktions- oder Netzverlauf","Funktions- und Netzverläufe"]},
  "shading-extend":{en:["gradient limit","gradient limits"],de:["Verlaufsbegrenzung","Verlaufsbegrenzungen"]},
  "shading-box":{en:["gradient bounding box","gradient bounding boxes"],de:["Verlaufsrahmen","Verlaufsrahmen"]},
  "radial-focal":{en:["off-centre radial gradient","off-centre radial gradients"],de:["exzentrischer radialer Verlauf","exzentrische radiale Verläufe"]},
  "colour-function":{en:["calculator colour function","calculator colour functions"],de:["berechnete Farbfunktion","berechnete Farbfunktionen"]},
  "colour-space":{en:["unsupported colour space","unsupported colour spaces"],de:["nicht unterstützter Farbraum","nicht unterstützte Farbräume"]},
  "calibrated-colour":{en:["calibrated colour space","calibrated colour spaces"],de:["kalibrierter Farbraum","kalibrierte Farbräume"]},
  "image-codec":{en:["image in an unsupported format","images in unsupported formats"],de:["Bild in nicht unterstütztem Format","Bilder in nicht unterstützten Formaten"]},
  "image-invalid":{en:["damaged image","damaged images"],de:["beschädigtes Bild","beschädigte Bilder"]},
  "image-limit":{en:["image over the pixel limit","images over the pixel limit"],de:["Bild über der Pixelgrenze","Bilder über der Pixelgrenze"]},
  "hairline":{en:["hairline width","hairline widths"],de:["Haarlinienstärke","Haarlinienstärken"]},
  "font-without-outlines":{en:["text without font outlines","texts without font outlines"],de:["Text ohne Schriftumrisse","Texte ohne Schriftumrisse"]},
  "type3-font":{en:["Type 3 font text","Type 3 font texts"],de:["Text in Type-3-Schrift","Texte in Type-3-Schrift"]},
  "vertical-text":{en:["vertical text","vertical texts"],de:["vertikaler Text","vertikale Texte"]},
  "invisible-text":{en:["invisible text","invisible texts"],de:["unsichtbarer Text","unsichtbare Texte"]},
  "text-clip":{en:["text clipping","text clippings"],de:["Textbeschneidung","Textbeschneidungen"]},
  "form-depth":{en:["too deeply nested object","too deeply nested objects"],de:["zu tief verschachteltes Objekt","zu tief verschachtelte Objekte"]},
  "missing-resource":{en:["broken reference","broken references"],de:["ungültiger Verweis","ungültige Verweise"]},
  "invalid-geometry":{en:["invalid shape","invalid shapes"],de:["ungültige Form","ungültige Formen"]},
  "optional-content-membership":{en:["layer visibility rule","layer visibility rules"],de:["Ebenensichtbarkeitsregel","Ebenensichtbarkeitsregeln"]},
  "rendering-intent":{en:["rendering intent","rendering intents"],de:["Renderingpriorität","Renderingprioritäten"]},
  "flatness":{en:["curve flatness setting","curve flatness settings"],de:["Einstellung der Kurvenglättung","Einstellungen der Kurvenglättung"]},
  "smoothness":{en:["gradient smoothness setting","gradient smoothness settings"],de:["Einstellung der Verlaufsglättung","Einstellungen der Verlaufsglättung"]},
  "stroke-adjustment":{en:["stroke adjustment","stroke adjustments"],de:["Konturanpassung","Konturanpassungen"]},
  "alpha-is-shape":{en:["alpha-as-shape setting","alpha-as-shape settings"],de:["Alpha-als-Form-Einstellung","Alpha-als-Form-Einstellungen"]},
  "transfer-function":{en:["transfer function","transfer functions"],de:["Transferfunktion","Transferfunktionen"]},
  "halftone":{en:["halftone screen","halftone screens"],de:["Halbtonraster","Halbtonraster"]},
  "black-generation":{en:["black generation function","black generation functions"],de:["Schwarzaufbaufunktion","Schwarzaufbaufunktionen"]},
  "undercolour-removal":{en:["undercolour removal function","undercolour removal functions"],de:["Unterfarbenentfernung","Unterfarbenentfernungen"]},
  "matte":{en:["preblended image edge","preblended image edges"],de:["vorgemischte Bildkante","vorgemischte Bildkanten"]},
  "text-knockout":{en:["text knockout setting","text knockout settings"],de:["Textaussparungs-Einstellung","Textaussparungs-Einstellungen"]},
  "isolated-page-group":{en:["isolated page group","isolated page groups"],de:["isolierte Seitengruppe","isolierte Seitengruppen"]},
  "group-depth":{en:["too deeply nested group","too deeply nested groups"],de:["zu tief verschachtelte Gruppe","zu tief verschachtelte Gruppen"]},
  "invalid-operator":{en:["damaged operator","damaged operators"],de:["beschädigter Operator","beschädigte Operatoren"]},
  "unknown-operator":{en:["unknown operator","unknown operators"],de:["unbekannter Operator","unbekannte Operatoren"]},
} as const;
export type PdfDroppedKind=keyof typeof PDF_DROPPED_LABELS;
export type PdfDropped=Partial<Record<PdfDroppedKind,number>>;
/** 📊️ The outcome of one page import. */
export interface PdfImportReport {pages:number;page:number;dropped:PdfDropped}
/** 🗣️ One text in every language; the shell picks. */
export interface PdfLabel {en:string;de:string}
/** 🗣️ The sentences of a report, English and German side by side. */
export function pdfImportSentences(report:PdfImportReport):PdfLabel[] {
  const sentences:PdfLabel[]=[];
  if(report.pages>1)sentences.push({en:`Imported page ${report.page} of ${report.pages}.`,de:`Seite ${report.page} von ${report.pages} importiert.`});
  const kinds=(Object.keys(PDF_DROPPED_LABELS) as PdfDroppedKind[]).filter(kind=>report.dropped[kind]);
  const list=(locale:keyof PdfLabel)=>kinds.map(kind=>`${report.dropped[kind]} ${PDF_DROPPED_LABELS[kind][locale][report.dropped[kind]===1?0:1]}`).join(", ");
  if(kinds.length)sentences.push({en:`Not imported from the PDF: ${list("en")}.`,de:`Nicht aus dem PDF übernommen: ${list("de")}.`});
  return sentences;
}
/** 🏷️ Sentences as one label; none when there is nothing to say. */
export function pdfNoticeLabel(sentences:PdfLabel[]):PdfLabel|undefined {
  return sentences.length?{en:sentences.map(sentence=>sentence.en).join(" "),de:sentences.map(sentence=>sentence.de).join(" ")}:undefined;
}
/** 📣️ Which page was taken and a count per kind left out; none for a complete single-page import. */
export function pdfImportNotice(report:PdfImportReport):PdfLabel|undefined {return pdfNoticeLabel(pdfImportSentences(report));}
