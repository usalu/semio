//! 📢️ Everything an SVG import cannot represent is counted by kind and told to the person, never dropped silently.
use std::collections::BTreeMap;
/// 🗂️ The kinds of source content Draw leaves out, in notice order.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum SvgDroppedKind {ClipPath,Mask,Filter,Pattern,Marker,RadialGradient,Gradient,TextFormatting,Font,Image,ExternalReference,Reference,Element,InvalidGeometry,Style,Animation}
impl SvgDroppedKind {
    /// 🔑️ The language-neutral key, shared with the TypeScript twin and the fixtures.
    pub fn key(self)->&'static str {
        match self {Self::ClipPath=>"clip-path",Self::Mask=>"mask",Self::Filter=>"filter",Self::Pattern=>"pattern",Self::Marker=>"marker",Self::RadialGradient=>"radial-gradient",Self::Gradient=>"gradient",Self::TextFormatting=>"text-formatting",Self::Font=>"font",Self::Image=>"image",Self::ExternalReference=>"external-reference",Self::Reference=>"reference",Self::Element=>"element",Self::InvalidGeometry=>"invalid-geometry",Self::Style=>"style",Self::Animation=>"animation"}
    }
    fn label(self,german:bool)->&'static str {
        let (en,de)=match self {
            Self::ClipPath=>("clipping paths","Beschneidungspfade"),Self::Mask=>("masks","Masken"),Self::Filter=>("filters","Filter"),Self::Pattern=>("pattern fills","Musterfüllungen"),
            Self::Marker=>("arrowheads and markers","Pfeilspitzen und Markierungen"),Self::RadialGradient=>("radial gradients","radiale Verläufe"),Self::Gradient=>("gradient settings","Verlaufseinstellungen"),
            Self::TextFormatting=>("text formatting","Textformatierungen"),Self::Font=>("fonts","Schriftarten"),Self::Image=>("images that are not embedded PNG","Bilder, die nicht als PNG eingebettet sind"),
            Self::ExternalReference=>("external files","externe Dateien"),Self::Reference=>("broken references","ungültige Verweise"),Self::Element=>("unsupported elements","nicht unterstützte Elemente"),
            Self::InvalidGeometry=>("invalid shapes","ungültige Formen"),Self::Style=>("unsupported styles","nicht unterstützte Stile"),Self::Animation=>("animations","Animationen"),
        };
        if german{de}else{en}
    }
}
pub type SvgDropped=BTreeMap<SvgDroppedKind,usize>;
/// 📣️ One sentence with a count per kind; empty when nothing was dropped.
pub fn svg_import_notice(dropped:&SvgDropped,german:bool)->String {
    let parts=dropped.iter().filter(|(_,count)|**count>0).map(|(kind,count)|format!("{} ×{count}",kind.label(german))).collect::<Vec<_>>();
    if parts.is_empty(){return String::new();}
    format!("{}: {}.",if german{"Nicht aus dem SVG übernommen"}else{"Not imported from the SVG"},parts.join(", "))
}
