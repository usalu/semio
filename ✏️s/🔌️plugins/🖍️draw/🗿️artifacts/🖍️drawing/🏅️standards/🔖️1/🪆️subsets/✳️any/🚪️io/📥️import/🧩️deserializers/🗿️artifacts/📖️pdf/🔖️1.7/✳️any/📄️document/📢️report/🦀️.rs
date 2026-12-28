//! 📢️ Everything a PDF page holds that the drawing does not, counted by kind and told to the person in both languages; twin of `🟦️.ts`.
use std::collections::BTreeMap;
use semio_ui_locale::LocalizedLabel;
macro_rules! kinds {($($variant:ident=>$key:literal,[$en_one:literal,$en_many:literal],[$de_one:literal,$de_many:literal];)*)=>{
    /// 🗂️ The kinds of source content Draw leaves out or approximates, in notice order.
    #[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
    pub enum PdfDroppedKind {$($variant),*}
    impl PdfDroppedKind {
        /// 🔑️ The language-neutral key, shared with the TypeScript twin and the fixtures.
        pub fn key(self)->&'static str {match self {$(Self::$variant=>$key),*}}
        /// 🔢️ The English and German noun for `count` of this kind.
        fn nouns(self,count:usize)->(&'static str,&'static str) {
            match self {$(Self::$variant=>if count==1 {($en_one,$de_one)} else {($en_many,$de_many)}),*}
        }
    }
}}
kinds! {
    Annotation=>"annotation",["annotation","annotations"],["Anmerkung","Anmerkungen"];
    SoftMask=>"soft-mask",["soft mask","soft masks"],["weiche Maske","weiche Masken"];
    BlendMode=>"blend-mode",["unknown blend mode","unknown blend modes"],["unbekannter Mischmodus","unbekannte Mischmodi"];
    Overprint=>"overprint",["overprint setting","overprint settings"],["Überdrucken-Einstellung","Überdrucken-Einstellungen"];
    Knockout=>"knockout",["knockout group","knockout groups"],["Aussparungsgruppe","Aussparungsgruppen"];
    TilingPattern=>"tiling-pattern",["tiling pattern","tiling patterns"],["Kachelmuster","Kachelmuster"];
    MeshShading=>"mesh-shading",["function or mesh shading","function and mesh shadings"],["Funktions- oder Netzverlauf","Funktions- und Netzverläufe"];
    ShadingExtend=>"shading-extend",["gradient limit","gradient limits"],["Verlaufsbegrenzung","Verlaufsbegrenzungen"];
    ShadingBox=>"shading-box",["gradient bounding box","gradient bounding boxes"],["Verlaufsrahmen","Verlaufsrahmen"];
    RadialFocal=>"radial-focal",["off-centre radial gradient","off-centre radial gradients"],["exzentrischer radialer Verlauf","exzentrische radiale Verläufe"];
    ColourFunction=>"colour-function",["calculator colour function","calculator colour functions"],["berechnete Farbfunktion","berechnete Farbfunktionen"];
    ColourSpace=>"colour-space",["unsupported colour space","unsupported colour spaces"],["nicht unterstützter Farbraum","nicht unterstützte Farbräume"];
    CalibratedColour=>"calibrated-colour",["calibrated colour space","calibrated colour spaces"],["kalibrierter Farbraum","kalibrierte Farbräume"];
    ImageCodec=>"image-codec",["image in an unsupported format","images in unsupported formats"],["Bild in nicht unterstütztem Format","Bilder in nicht unterstützten Formaten"];
    ImageInvalid=>"image-invalid",["damaged image","damaged images"],["beschädigtes Bild","beschädigte Bilder"];
    ImageLimit=>"image-limit",["image over the pixel limit","images over the pixel limit"],["Bild über der Pixelgrenze","Bilder über der Pixelgrenze"];
    Hairline=>"hairline",["hairline width","hairline widths"],["Haarlinienstärke","Haarlinienstärken"];
    FontWithoutOutlines=>"font-without-outlines",["text without font outlines","texts without font outlines"],["Text ohne Schriftumrisse","Texte ohne Schriftumrisse"];
    Type3Font=>"type3-font",["Type 3 font text","Type 3 font texts"],["Text in Type-3-Schrift","Texte in Type-3-Schrift"];
    VerticalText=>"vertical-text",["vertical text","vertical texts"],["vertikaler Text","vertikale Texte"];
    InvisibleText=>"invisible-text",["invisible text","invisible texts"],["unsichtbarer Text","unsichtbare Texte"];
    TextClip=>"text-clip",["text clipping","text clippings"],["Textbeschneidung","Textbeschneidungen"];
    FormDepth=>"form-depth",["too deeply nested object","too deeply nested objects"],["zu tief verschachteltes Objekt","zu tief verschachtelte Objekte"];
    MissingResource=>"missing-resource",["broken reference","broken references"],["ungültiger Verweis","ungültige Verweise"];
    InvalidGeometry=>"invalid-geometry",["invalid shape","invalid shapes"],["ungültige Form","ungültige Formen"];
    Membership=>"optional-content-membership",["layer visibility rule","layer visibility rules"],["Ebenensichtbarkeitsregel","Ebenensichtbarkeitsregeln"];
    RenderingIntent=>"rendering-intent",["rendering intent","rendering intents"],["Renderingpriorität","Renderingprioritäten"];
    Flatness=>"flatness",["curve flatness setting","curve flatness settings"],["Einstellung der Kurvenglättung","Einstellungen der Kurvenglättung"];
    Smoothness=>"smoothness",["gradient smoothness setting","gradient smoothness settings"],["Einstellung der Verlaufsglättung","Einstellungen der Verlaufsglättung"];
    StrokeAdjustment=>"stroke-adjustment",["stroke adjustment","stroke adjustments"],["Konturanpassung","Konturanpassungen"];
    AlphaIsShape=>"alpha-is-shape",["alpha-as-shape setting","alpha-as-shape settings"],["Alpha-als-Form-Einstellung","Alpha-als-Form-Einstellungen"];
    TransferFunction=>"transfer-function",["transfer function","transfer functions"],["Transferfunktion","Transferfunktionen"];
    Halftone=>"halftone",["halftone screen","halftone screens"],["Halbtonraster","Halbtonraster"];
    BlackGeneration=>"black-generation",["black generation function","black generation functions"],["Schwarzaufbaufunktion","Schwarzaufbaufunktionen"];
    UndercolorRemoval=>"undercolour-removal",["undercolour removal function","undercolour removal functions"],["Unterfarbenentfernung","Unterfarbenentfernungen"];
    Matte=>"matte",["preblended image edge","preblended image edges"],["vorgemischte Bildkante","vorgemischte Bildkanten"];
    TextKnockout=>"text-knockout",["text knockout setting","text knockout settings"],["Textaussparungs-Einstellung","Textaussparungs-Einstellungen"];
    IsolatedGroup=>"isolated-page-group",["isolated page group","isolated page groups"],["isolierte Seitengruppe","isolierte Seitengruppen"];
    GroupDepth=>"group-depth",["too deeply nested group","too deeply nested groups"],["zu tief verschachtelte Gruppe","zu tief verschachtelte Gruppen"];
    InvalidOperator=>"invalid-operator",["damaged operator","damaged operators"],["beschädigter Operator","beschädigte Operatoren"];
    UnknownOperator=>"unknown-operator",["unknown operator","unknown operators"],["unbekannter Operator","unbekannte Operatoren"];
}
pub type PdfDropped=BTreeMap<PdfDroppedKind,usize>;
/// 📊️ The outcome of one page import.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct PdfImportReport {pub pages:usize,pub page:usize,pub dropped:PdfDropped}
/// 🗣️ The sentences of a report, English and German side by side.
pub fn pdf_import_sentences(report:&PdfImportReport)->Vec<(String,String)> {
    let mut sentences=Vec::new();
    if report.pages>1 {
        sentences.push((format!("Imported page {} of {}.",report.page,report.pages),format!("Seite {} von {} importiert.",report.page,report.pages)));
    }
    let (en,de):(Vec<_>,Vec<_>)=report.dropped.iter().filter(|(_,count)|**count>0).map(|(kind,count)|{
        let (en,de)=kind.nouns(*count);
        (format!("{count} {en}"),format!("{count} {de}"))
    }).unzip();
    if !en.is_empty() {
        sentences.push((format!("Not imported from the PDF: {}.",en.join(", ")),format!("Nicht aus dem PDF übernommen: {}.",de.join(", "))));
    }
    sentences
}
/// 🏷️ Sentences as one label; none when there is nothing to say.
pub fn pdf_notice_label(sentences:Vec<(String,String)>)->Option<LocalizedLabel> {
    if sentences.is_empty() {return None;}
    let (en,de):(Vec<_>,Vec<_>)=sentences.into_iter().unzip();
    Some(LocalizedLabel::native(&en.join(" "),&de.join(" ")))
}
/// 📣️ Which page was taken and a count per kind left out; none for a complete single-page import.
pub fn pdf_import_notice(report:&PdfImportReport)->Option<LocalizedLabel> {pdf_notice_label(pdf_import_sentences(report))}
