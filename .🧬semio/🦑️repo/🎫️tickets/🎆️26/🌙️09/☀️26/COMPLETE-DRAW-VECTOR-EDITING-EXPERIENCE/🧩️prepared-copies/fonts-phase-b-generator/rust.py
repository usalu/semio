exec(open('/private/tmp/claude-501/s/246139639898/scratchpad/pb/gen.py').read())
M=A+"🧬️schema/🦀️.rs"; SN=A+"🧬️schema/📸️snapshot/🦀️.rs"; DF=A+"🧬️schema/🔺️diff/🦀️.rs"; AP=A+"🧬️schema/🔺️diff/🩹️apply-delta/🦀️.rs"
MAP="semio_framework_value::paged::PagedMap<crate::fonts::DrawingFontAsset, {usize::MAX}>"
ART="    pub artboard: Option<DrawingArtboard>,\n"
# model
sub(M,ART,ART+"    #[state(artifact)]\n    pub fonts: "+MAP+",\n","artifact")
sub(SN,ART,ART+'    #[state(artifact)]\n    #[value(default, skip_serializing_if = "semio_framework_value::paged::PagedMap::is_empty")]\n    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "semio_framework_value::paged::PagedMap::is_empty"))]\n    pub fonts: '+MAP+",\n","appended last, omitted when empty")
sub(M,"    pub path: Option<crate::text_path::DrawingTextPath>,\n","    pub path: Option<crate::text_path::DrawingTextPath>,\n    #[value(skip_serializing_if = \"Option::is_none\")]\n    #[cfg_attr(any(test, feature = \"testkit\"), serde(skip_serializing_if = \"Option::is_none\"))]\n    #[dsl(block)]\n    pub font: Option<crate::fonts::DrawingTextFont>,\n","a text names a carried family")
# literals
BOARD="artboard: Some(DrawingArtboard { width: 1024.0, height: 1024.0 })"
sub(M,"assets: Default::default(), "+BOARD,"assets: Default::default(), "+BOARD+", fonts: Default::default()")
sub(M,"        assets: Default::default(),\n        "+BOARD+",\n","        assets: Default::default(),\n        "+BOARD+",\n        fonts: Default::default(),\n")
sub(M,"assets: self.assets.clone(), artboard: self.artboard.clone() }","assets: self.assets.clone(), artboard: self.artboard.clone(), fonts: self.fonts.clone() }")
sub(M,"assets: snapshot.assets, artboard: snapshot.artboard }","assets: snapshot.assets, artboard: snapshot.artboard, fonts: snapshot.fonts }")
sub(M,"        self.artboard = snapshot.artboard;\n","        self.artboard = snapshot.artboard;\n        self.fonts = snapshot.fonts;\n")
sub(SN,"assets: semio_framework_value::paged::PagedMap::default(), "+BOARD+" }","assets: semio_framework_value::paged::PagedMap::default(), "+BOARD+", fonts: Default::default() }")
MIN=A+"🧬️schema/📸️snapshot/🌱️minimal/🦀️.rs"
n=cur(MIN).count("artboard: Some(DrawingArtboard { width, height }) }")
sub(MIN,"artboard: Some(DrawingArtboard { width, height }) }","artboard: Some(DrawingArtboard { width, height }), fonts: Default::default() }",times=n)
sub(A+"🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs","assets:Default::default(),artboard:None}","assets:Default::default(),artboard:None,fonts:Default::default()}","COMPILER+TEST: the sqlite reader and writer still have no font table")
for f in ["🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs","🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs"]:
    sub(A+f,"artboard: Some(DrawingArtboard { width: 640.0, height: 480.0 }),","artboard: Some(DrawingArtboard { width: 640.0, height: 480.0 }),\n        fonts: Default::default(),")
# diff
sub(DF,"    pub artboard: Option<Option<DrawingArtboard>>,\n","    pub artboard: Option<Option<DrawingArtboard>>,\n    #[state(artifact)]\n    pub fonts: Option<DrawingFontsDelta>,\n")
s=cur(DF); i=s.index("pub struct DrawingAssetsDelta {"); end=s.index("}\n",i)+2; block=s[s.rfind("\n\n",0,i)+2:end]
sub(DF,block,block+"\n/// 🔤️ Font-map wrapper so optional map diffs stay scalar across formats.\n"+block[block.index("#[derive"):].replace("DrawingAssetsDelta","DrawingFontsDelta").replace("DrawingImageAsset","semio_s_artifact_draw_drawing_model::fonts::DrawingFontAsset"))
sub(DF,"pub struct DrawingTextPathPatch { pub value: Option<semio_s_artifact_draw_drawing_model::text_path::DrawingTextPath> }\n","pub struct DrawingTextPathPatch { pub value: Option<semio_s_artifact_draw_drawing_model::text_path::DrawingTextPath> }\n\n#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue)]\n#[cfg_attr(any(test, feature = \"testkit\"), derive(serde::Serialize, serde::Deserialize))]\n#[value(default)]\npub struct DrawingTextFontPatch { pub value: Option<semio_s_artifact_draw_drawing_model::fonts::DrawingTextFont> }\n")
sub(DF,"    pub text_path: Option<DrawingTextPathPatch>,\n","    pub text_path: Option<DrawingTextPathPatch>,\n    #[value(default,skip_serializing_if=\"Option::is_none\")]\n    #[cfg_attr(any(test, feature = \"testkit\"),serde(default,skip_serializing_if=\"Option::is_none\"))]\n    pub text_font: Option<DrawingTextFontPatch>,\n")
# apply
sub(AP,"|| patch.text_path.is_some() {","|| patch.text_path.is_some() || patch.text_font.is_some() {")
sub(AP,"text.path=path.value.clone();}","text.path=path.value.clone();}\n        if let Some(font)=&patch.text_font{if font.value.as_ref().is_some_and(|value|value.family.is_empty()||value.family.len()>512||!(1..=1000).contains(&value.weight)){return Err(protocol::MutationApplyError::new(\"mutation.apply.invalid-value\",\"Invalid text font\"));}text.font=font.value.clone();}")
sub(AP,"inverse.text_path=Some(DrawingTextPathPatch{value:text.path.clone()});}","inverse.text_path=Some(DrawingTextPathPatch{value:text.path.clone()});}\n                if self.text_font.is_some(){inverse.text_font=Some(DrawingTextFontPatch{value:text.font.clone()});}")
sub(AP,"        take!(text_path);\n","        take!(text_path);\n        take!(text_font);\n")
sub(AP,"/// 🔎️ A removed asset must exist; checked before anything changes.","/// 🔎️ A removed font must exist; checked before anything changes.\nfn check_fonts_delta(fonts: &PagedMap<semio_s_artifact_draw_drawing_model::fonts::DrawingFontAsset, {usize::MAX}>, delta: &DrawingFontsDelta) -> protocol::MutationApplyResult<()> {\n    for (key, value) in &delta.entries {\n        if value.is_none() && fonts.get(key).is_none() {\n            return Err(protocol::MutationApplyError::new(\"mutation.apply.missing-target\", \"removed font does not exist\").at([key.as_str()]));\n        }\n    }\n    Ok(())\n}\n\nfn apply_fonts_delta(fonts: &mut PagedMap<semio_s_artifact_draw_drawing_model::fonts::DrawingFontAsset, {usize::MAX}>, delta: &DrawingFontsDelta) {\n    for (key, value) in &delta.entries {\n        match value {\n            Some(font) => {\n                fonts.insert(key.clone(), font.clone());\n            }\n            None => {\n                fonts.remove(key);\n            }\n        }\n    }\n}\n\n/// 🔎️ A removed asset must exist; checked before anything changes.","COMPILER: the key types of RetainedOrderedMap and PagedMap follow the asset delta")
sub(AP,"impl MutationDiff<DrawingSnapshot> for DrawingDiff {}","impl DrawingFontsDelta {\n    /// 🔁️ The entries that restore the BASE value of every key this delta touches.\n    pub(super) fn inverse(&self, base: &PagedMap<semio_s_artifact_draw_drawing_model::fonts::DrawingFontAsset, {usize::MAX}>) -> Self {\n        Self { entries: self.entries.keys().map(|key| (key.clone(), base.get(key).cloned())).collect() }\n    }\n}\n\nimpl MutationDiff<DrawingSnapshot> for DrawingDiff {}")
sub(AP,"        match (&mut self.assets, other.assets) {","        match (&mut self.fonts, other.fonts) {\n            (Some(dst), Some(src)) => dst.entries.cold_extend(src.entries.into_entries()),\n            (None, Some(src)) => self.fonts = Some(src),\n            _ => {}\n        }\n        match (&mut self.assets, other.assets) {")
sub(AP,"        if let Some(assets) = &self.assets {\n            check_assets_delta","        if let Some(fonts) = &self.fonts {\n            check_fonts_delta(&unpublished.fonts, fonts).map_err(|error| error.under([\"fonts\"]))?;\n        }\n        if let Some(assets) = &self.assets {\n            check_assets_delta")
sub(AP,"            apply_assets_delta(&mut unpublished.assets, assets);\n        }\n","            apply_assets_delta(&mut unpublished.assets, assets);\n        }\n        if let Some(fonts) = &self.fonts {\n            apply_fonts_delta(&mut unpublished.fonts, fonts);\n        }\n")
sub(AP,"self.assets.as_ref().is_none_or(|assets| assets.entries.is_empty())","self.assets.as_ref().is_none_or(|assets| assets.entries.is_empty()) && self.fonts.as_ref().is_none_or(|fonts| fonts.entries.is_empty())")
sub(AP,"            artboard: self.artboard.as_ref().map(|_| base.artboard.clone()),\n","            artboard: self.artboard.as_ref().map(|_| base.artboard.clone()),\n            fonts: self.fonts.as_ref().map(|delta| delta.inverse(&base.fonts)),\n")
# mutations
MU=A+"🧬️schema/🧬️mutations/🦀️.rs"
sub(MU,"use semio_s_artifact_draw_drawing_structure::remove_image_asset::mutation::RemoveImageAsset;\n","use semio_s_artifact_draw_drawing_structure::remove_image_asset::mutation::RemoveImageAsset;\nuse semio_s_artifact_draw_drawing_structure::import_font_asset::mutation::ImportFontAsset;\nuse semio_s_artifact_draw_drawing_structure::remove_font_asset::mutation::RemoveFontAsset;\nuse semio_s_artifact_draw_drawing_style::replace_text_font::mutation::ReplaceTextFont;\n")
sub(MU,"    ReplaceTextPath(ReplaceTextPath),\n}","    ReplaceTextPath(ReplaceTextPath),\n    ImportFontAsset(ImportFontAsset),\n    RemoveFontAsset(RemoveFontAsset),\n    ReplaceTextFont(ReplaceTextFont),\n}","appended last; the landing order assigns the binary tags")
# Cargo
for crate in [A+"🧬️schema/📦️packages/🦀️rust/Cargo.toml",P+"🧱️structure/📦️packages/🦀️rust/Cargo.toml"]:
    rel=os.path.relpath(R+"🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/📦️packages/🦀️rust",R+os.path.dirname(crate))
    sub(crate,"[dependencies]\n",'[dependencies]\nsemio-framework-2d-text-font = { path = "'+rel+'" }\n')
done()
# remaining literals and the hand-written field table
sub(M,'path: "path" if |body: &DrawingTextBody| body.path.is_some() }','path: "path" if |body: &DrawingTextBody| body.path.is_some(), font: "font" if |body: &DrawingTextBody| body.font.is_some() }',"field names of the text record")
for f in ["🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs","🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs","🚪️io/🧪️tests/🔬️unit/🦀️.rs","🧬️schema/🧪️tests/🔬️unit/🦀️.rs"]:
    sub(A+f,"typography: None, path: None }","typography: None, path: None, font: None }",times=cur(A+f).count("typography: None, path: None }"))
done()
