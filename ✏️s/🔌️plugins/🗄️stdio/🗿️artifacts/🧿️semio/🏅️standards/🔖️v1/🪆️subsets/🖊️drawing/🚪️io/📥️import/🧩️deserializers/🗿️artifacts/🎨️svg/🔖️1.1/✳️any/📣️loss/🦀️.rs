//! 📣️ What the SVG import had to adjust or leave out, as shared notices; wording fixture `🧫️fixtures/📣️.json`.

use semio_s_artifact_stdio_semio_drawing::io::refusal::Notice;

macro_rules! losses {
    ($($code:ident $key:literal $en:literal $de:literal)*) => {
        /// 🩹️ One kind of adjustment of an SVG import.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum SvgLossCode { $($code),* }

        impl SvgLossCode {
            /// 📚️ Every code.
            pub const ALL: &'static [Self] = &[$(Self::$code),*];

            /// 🔤️ The fixture key of this code.
            pub const fn key(self) -> &'static str {
                match self { $(Self::$code => $key),* }
            }

            /// 💬️ The English and German sentences of this code.
            pub const fn sentences(self) -> (&'static str, &'static str) {
                match self { $(Self::$code => ($en, $de)),* }
            }
        }
    };
}

losses! {
    StyleRule "styleRule" "a style sheet rule with an unsupported selector is ignored" "eine Stylesheet-Regel mit nicht unterstütztem Selektor wird ignoriert"
    ValueIgnored "valueIgnored" "an invalid or unsupported value is ignored" "ein ungültiger oder nicht unterstützter Wert wird ignoriert"
    DataTruncated "dataTruncated" "path or point data is read up to its first error" "Pfad- oder Punktdaten werden bis zum ersten Fehler gelesen"
    HiddenDropped "hiddenDropped" "a hidden element is left out" "ein ausgeblendetes Element wird weggelassen"
    ElementDropped "elementDropped" "an element without a drawing equivalent is left out" "ein Element ohne Entsprechung in der Zeichnung wird weggelassen"
    AnimationDropped "animationDropped" "animations and scripts are left out" "Animationen und Skripte werden weggelassen"
    ReferenceMissing "referenceMissing" "a reference to a missing element is ignored" "ein Verweis auf ein fehlendes Element wird ignoriert"
    ReferenceCut "referenceCut" "a reference loop or too large expansion is cut off" "eine Verweisschleife oder zu große Vervielfältigung wird abgeschnitten"
    EffectDropped "effectDropped" "a mask, filter, marker or blend effect is not applied" "ein Masken-, Filter-, Markierungs- oder Mischeffekt wird nicht angewendet"
    PatternDropped "patternDropped" "a pattern fill is replaced by its fallback colour or left out" "eine Musterfüllung wird durch ihre Ersatzfarbe ersetzt oder weggelassen"
    GradientSpread "gradientSpread" "a repeating or reflecting gradient ends in its outer colours" "ein wiederholender oder spiegelnder Verlauf endet in seinen Randfarben"
    GradientFocal "gradientFocal" "the focal point of a radial gradient is moved to its centre" "der Brennpunkt eines Radialverlaufs wird in dessen Mitte gelegt"
    StrokeGradient "strokeGradient" "a gradient on a stroke is replaced by its average colour" "ein Verlauf auf einer Kontur wird durch seine mittlere Farbe ersetzt"
    TextGradient "textGradient" "a gradient sized by the text box is replaced by its average colour" "ein auf den Textrahmen bezogener Verlauf wird durch seine mittlere Farbe ersetzt"
    ClipRule "clipRule" "the even-odd clip rule is read as non-zero" "die Beschnittregel evenodd wird als nonzero gelesen"
    ClipNested "clipNested" "of two nested clip paths only one is kept" "von zwei verschachtelten Beschnittpfaden bleibt nur einer"
    ClipUnion "clipUnion" "overlapping shapes of one clip path may cancel each other" "überlappende Formen eines Beschnittpfads können sich gegenseitig aufheben"
    ClipContent "clipContent" "text or a shape function in a clip path is not applied" "Text oder eine Formfunktion in einem Beschnittpfad wird nicht angewendet"
    ClippedAway "clippedAway" "an element clipped away completely is left out" "ein vollständig weggeschnittenes Element wird weggelassen"
    GroupOpacity "groupOpacity" "the opacity of a group is applied to each of its shapes" "die Deckkraft einer Gruppe wird auf jede ihrer Formen angewendet"
    ImageEffect "imageEffect" "opacity or clipping of an image is not kept" "Deckkraft oder Beschnitt eines Bildes bleibt nicht erhalten"
    ImageSkewed "imageSkewed" "a skewed image is placed without its skew" "ein geschertes Bild wird ohne seine Scherung platziert"
    ImageDropped "imageDropped" "an image that is not embedded as base64 data is left out" "ein nicht als Base64-Daten eingebettetes Bild wird weggelassen"
    DashOffset "dashOffset" "the dash offset adds a dot at round or square line ends" "der Strichversatz ergänzt bei runden oder eckigen Linienenden einen Punkt"
    StrokeUnevenScale "strokeUnevenScale" "a stroke under an uneven scale or skew keeps its average width" "eine Kontur unter ungleicher Skalierung oder Scherung behält ihre mittlere Breite"
    TextRunsMerged "textRunsMerged" "positioned or styled text runs are merged into one text" "positionierte oder gestaltete Textabschnitte werden zu einem Text zusammengefasst"
    TextStyle "textStyle" "anchor, weight, slant, spacing and decoration of text are not stored" "Ausrichtung, Stärke, Neigung, Abstände und Auszeichnung von Text werden nicht gespeichert"
    TextMetadata "textMetadata" "a font family or size that cannot be stored is left out" "eine nicht speicherbare Schriftfamilie oder Schriftgröße wird weggelassen"
    ViewportScale "viewportScale" "the drawing keeps the view box units, not the stated page size" "die Zeichnung behält die Einheiten der viewBox, nicht die angegebene Seitengröße"
}

impl SvgLossCode {
    /// 📣️ The shared notice of this adjustment about `subject`, the first element or value it concerns.
    pub fn notice(self, subject: &str) -> Notice {
        let (en, de) = self.sentences();
        Notice::new(&format!("import.{}", self.key()), &[("subject", subject.to_string())], format!("{en}: {subject}"), format!("{de}: {subject}"))
    }
}

/// 📝️ Records `code` once per import, keeping the first subject it concerned.
pub fn note(notices: &mut Vec<Notice>, code: SvgLossCode, subject: &str) {
    let notice = code.notice(subject);
    if !notices.iter().any(|held| held.code == notice.code) {
        notices.push(notice);
    }
}
