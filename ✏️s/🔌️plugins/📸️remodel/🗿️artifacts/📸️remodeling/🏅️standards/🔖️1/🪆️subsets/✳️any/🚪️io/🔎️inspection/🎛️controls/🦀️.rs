//! 🎛️ What a window that inspects a reconstruction chooses and says: the choice, keyboard operable controls that
//! dispatch `setInspection{field, value}` to the window's own app, the point colouring legend and the depth, confidence
//! and match views. The editor and the viewer pass their own controller and state.

use super::*;
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, InputKind};
use semio_plugin::{BuiltNode, Locale, PluginAssemblyError, Trigger, UiAssemblyResult, UiText, UiValue};
use semio_ui_contract as ui;

/// 🗳️ What a window shows of the inspection data; an empty text is the default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InspectionChoice {
    /// 🎯️ `photo`, `error` or `views`.
    pub point_colours: String,
    /// 🖼️ `photo`, `depth`, `confidence` or `matches`.
    pub picture: String,
    /// 🌫️ The dense view of a window without a frame cursor.
    pub view: u32,
    /// 👯️ The matched pair.
    pub pair: u32,
    /// 🔬️ The correspondence looked at closely, from 1; `0` shows the whole pictures.
    pub match_number: u32,
}

impl InspectionChoice {
    /// ✍️ Sets `field` to `value`; `false` for an unknown field or value. The `…Number` fields count from 1.
    pub fn choose(&mut self, field: &str, value: &str) -> bool {
        let whole = value.parse::<u32>().ok();
        let index = |at: &mut u32, chosen: Option<u32>| chosen.map(|chosen| *at = chosen).is_some();
        match field {
            "pointColours" if ["photo", "error", "views"].contains(&value) => self.point_colours = value.into(),
            "picture" if ["photo", "depth", "confidence", "matches"].contains(&value) => self.picture = value.into(),
            "view" => return index(&mut self.view, whole),
            "viewNumber" => return index(&mut self.view, whole.and_then(|number| number.checked_sub(1))),
            "pair" | "pairNumber" => {
                let chosen = if field == "pair" { whole } else { whole.and_then(|number| number.checked_sub(1)) };
                self.match_number = 0;
                return index(&mut self.pair, chosen);
            }
            "match" => return index(&mut self.match_number, whole),
            _ => return false,
        }
        true
    }

    /// 🎨️ Whether points are coloured by quality: `Some(true)` by view count, `Some(false)` by error.
    pub fn by_views(&self) -> Option<bool> {
        match self.point_colours.as_str() {
            "error" => Some(false),
            "views" => Some(true),
            _ => None,
        }
    }
}

/// 📦️ What the window shows of a picture inspection: the surface that replaces its own, and the controls beside it.
pub struct Inspected {
    pub surface: Option<BuiltNode>,
    pub controls: Vec<BuiltNode>,
}

/// 🎞️ Which frame's depth a window shows: the one under its frame cursor, or the dense view it chose.
#[derive(Clone, Copy, Debug)]
pub enum DepthFrame<'a> {
    Cursor(Option<(&'a str, u32)>),
    Chosen,
}

/// 🧯️ The one fault of this module.
fn failed() -> PluginAssemblyError {
    PluginAssemblyError::new("ui.inspection", "an inspection control could not be assembled")
}

fn label(text: &str) -> UiAssemblyResult<ui::Label> {
    ui::Label::try_from(text).map_err(|_| failed())
}

fn text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(failed)
}

/// 📊️ Whether persisted reconstruction outputs exist, excluding the default or imported mesh.
pub(super) fn quality_has_results(scene: &RemodelingSnapshot) -> bool {
    let results = &scene.results;
    results.sparse.is_some() || results.dense.is_some() || results.trajectory.is_some() || results.qc.is_some()
}

/// 🧭️ The unavailable point-quality explanation for the persisted reconstruction state.
pub(super) fn quality_missing_words(has_results: bool) -> (&'static str, &'static str) {
    if has_results {
        ("Point quality data is unavailable for this document.", "Für dieses Dokument sind keine Punktqualitätsdaten verfügbar.")
    } else {
        ("No reconstruction data is available yet. Point quality colours require reconstruction data.", "Noch sind keine Rekonstruktionsdaten verfügbar. Punktqualitätsfarben benötigen Rekonstruktionsdaten.")
    }
}

/// 🪪️ The window kind's controls: whom they address, how their ids begin and which language they speak.
#[derive(Clone, Copy, Debug)]
pub struct InspectionControls {
    pub controller: &'static str,
    pub prefix: &'static str,
    pub locale: Locale,
}

impl InspectionControls {
    /// 🗣️ The text of the addressed language.
    pub fn said(self, en: &str, de: &str) -> String {
        semio_plugin::surface_name(self.locale, en, de).to_string()
    }

    fn id(self, name: &str) -> String {
        format!("{}.{name}", self.prefix)
    }

    /// 📝️ One sentence.
    pub fn note(self, name: &str, message: String) -> UiAssemblyResult<BuiltNode> {
        ui::text(label(&message)?).try_id(self.id(name)).map_err(|_| failed())?.try_build().map_err(|_| failed())
    }

    fn chosen(self, field: &str, value: Option<String>) -> UiAssemblyResult<(semio_plugin::ActionId, UiValue)> {
        let mut args = semio_plugin::UiMapBuilder::try_new().ok_or_else(failed)?;
        args.push("field".to_owned(), UiValue::Text(text(field)?)).map_err(|_| failed())?;
        if let Some(value) = value {
            args.push("value".to_owned(), UiValue::Text(text(&value)?)).map_err(|_| failed())?;
        }
        let (action, args) = semio_plugin::ActionFactory::new(self.controller).action("setInspection", Some(UiValue::Map(args.finish())))?;
        Ok((action, args.ok_or_else(failed)?))
    }

    /// 🔽️ A named choice of `items` as `(value, label)`.
    pub fn select(self, name: &str, field: &str, title: &str, value: &str, items: &[(&str, String)]) -> UiAssemblyResult<BuiltNode> {
        let (action, args) = self.chosen(field, None)?;
        let mut builder = ui::select(text(value)?).try_id(self.id(name)).map_err(|_| failed())?;
        for (item, shown) in items {
            builder = builder.try_item(text(item)?, label(shown)?).map_err(|_| failed())?;
        }
        let mut node = builder.try_on_with(Trigger::Change, action, args).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
        node.accessibility.label = Some(label(title)?);
        Ok(node)
    }

    /// 🔢️ A named number field from 1 to `count` showing `shown`, setting `field` to what is typed.
    pub fn number(self, name: &str, field: &str, title: &str, shown: usize, count: usize) -> UiAssemblyResult<BuiltNode> {
        let (action, args) = self.chosen(field, None)?;
        let mut node = ui::input(InputKind::Number).value(text(&shown.to_string())?).min(1.0).max(count as f64).step(1.0).try_id(self.id(name)).map_err(|_| failed())?.try_on_with(Trigger::Change, action, args).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
        node.accessibility.label = Some(label(title)?);
        Ok(node)
    }

    /// 🔘️ A button that sets `field` to `value`.
    pub fn button(self, name: &str, field: &str, value: usize, title: &str) -> UiAssemblyResult<BuiltNode> {
        let (action, args) = self.chosen(field, Some(value.to_string()))?;
        ui::button(label(title)?).try_id(self.id(name)).map_err(|_| failed())?.try_on_with(Trigger::Activate, action, args).map_err(|_| failed())?.try_build().map_err(|_| failed())
    }

    /// 🗝️ The point colouring choice and, once one is chosen, its legend in words.
    pub fn point_legend(self, scene: &RemodelingSnapshot, choice: &InspectionChoice) -> UiAssemblyResult<Vec<BuiltNode>> {
        let value = if choice.point_colours.is_empty() { "photo" } else { &choice.point_colours };
        let items = [("photo", self.said("As photographed", "Wie fotografiert")), ("error", self.said("Reprojection error", "Rückprojektionsfehler")), ("views", self.said("Number of pictures", "Anzahl Bilder"))];
        let mut nodes = vec![self.select("point-colours", "pointColours", &self.said("Point colours", "Punktfarben"), value, &items)?];
        let Some(by_views) = choice.by_views() else { return Ok(nodes) };
        let message = match point_quality(scene) {
            None => {
                let (en, de) = quality_missing_words(quality_has_results(scene));
                self.said(en, de)
            },
            Some(quality) => {
                let [a, b, c, d] = class_counts(&quality, by_views);
                match by_views {
                    false => self.said(&format!("Reprojection error: blue below 0.5 px ({a}), light blue 0.5 to 1 px ({b}), orange 1 to 2 px ({c}), red 2 px or more ({d})."), &format!("Rückprojektionsfehler: blau unter 0,5 px ({a}), hellblau 0,5 bis 1 px ({b}), orange 1 bis 2 px ({c}), rot ab 2 px ({d}).")),
                    true => self.said(&format!("Pictures per point: blue 6 or more ({a}), light blue 4 or 5 ({b}), orange 3 ({c}), red 2 or fewer ({d})."), &format!("Bilder je Punkt: blau ab 6 ({a}), hellblau 4 oder 5 ({b}), orange 3 ({c}), rot höchstens 2 ({d}).")),
                }
            }
        };
        nodes.push(self.note("point-legend", message)?);
        Ok(nodes)
    }

    /// 🔎️ The choice of what to show and the chosen picture inspection; `photo` names the window's own view.
    pub fn pictures(self, scene: &RemodelingSnapshot, choice: &InspectionChoice, photo: (&str, &str), frame: DepthFrame<'_>) -> UiAssemblyResult<Inspected> {
        let value = if choice.picture.is_empty() { "photo" } else { &choice.picture };
        let mut shown = match value {
            "depth" => self.depth(scene, choice, frame, false)?,
            "confidence" => self.depth(scene, choice, frame, true)?,
            "matches" => self.matches(scene, choice)?,
            _ => Inspected { surface: None, controls: Vec::new() },
        };
        let items = [("photo", self.said(photo.0, photo.1)), ("depth", self.said("Depth", "Tiefe")), ("confidence", self.said("Confidence", "Verlässlichkeit")), ("matches", self.said("Matches between two pictures", "Zuordnungen zweier Bilder"))];
        shown.controls.insert(0, self.select("picture", "picture", &self.said("Show", "Anzeigen"), value, &items)?);
        Ok(shown)
    }

    fn surface(self, at: impl Fn(u32) -> Option<CanvasView>) -> UiAssemblyResult<Option<BuiltNode>> {
        inspection_surface(&self.id("inspection"), &self.said("Inspection view", "Prüfansicht"), at)
    }

    fn empty(self, message: String) -> UiAssemblyResult<Inspected> {
        Ok(Inspected { surface: None, controls: vec![self.note("inspection-empty", message)?] })
    }

    fn depth(self, scene: &RemodelingSnapshot, choice: &InspectionChoice, frame: DepthFrame<'_>, confidence: bool) -> UiAssemblyResult<Inspected> {
        let Some(views) = depth_views(scene).filter(|views| !views.views.is_empty()) else {
            return self.empty(self.said("Depth and confidence appear once you run the reconstruction with dense reconstruction.", "Tiefe und Verlässlichkeit erscheinen, sobald die Rekonstruktion mit dichter Rekonstruktion gelaufen ist."));
        };
        let count = views.views.len();
        let index = match frame {
            DepthFrame::Cursor(at) => at.and_then(|(stream, index)| views.views.iter().position(|view| view.stream_id == stream && view.frame_index == index)),
            DepthFrame::Chosen => Some((choice.view as usize).min(count - 1)),
        };
        let Some(index) = index else {
            return self.empty(self.said(&format!("This picture has no depth; {count} of the pictures do. Step to another frame."), &format!("Dieses Bild hat keine Tiefe; {count} der Bilder haben sie. Zu einem anderen Bild wechseln.")));
        };
        let view = &views.views[index];
        let surface = self.surface(|_| depth_picture_view(scene, view, confidence))?;
        let legend = match confidence {
            false => self.said(&format!("Depth: yellow is near ({:.2}), violet is far ({:.2}), black is unknown.", view.nearest, view.farthest), &format!("Tiefe: Gelb ist nah ({:.2}), Violett ist fern ({:.2}), Schwarz ist unbekannt.", view.nearest, view.farthest)),
            true => self.said("Confidence: yellow is sure, violet is unsure, black has no depth.", "Verlässlichkeit: Gelb ist sicher, Violett unsicher, Schwarz ohne Tiefe."),
        };
        let mut controls = vec![self.note("inspection-legend", legend)?];
        if views.omitted > 0 {
            controls.push(self.note("inspection-omitted", self.said(&format!("{} further depth pictures were too large to keep.", views.omitted), &format!("{} weitere Tiefenbilder waren zu groß zum Speichern.", views.omitted)))?);
        }
        if matches!(frame, DepthFrame::Chosen) {
            controls.push(self.note("view", format!("{} {} / {count}: {}", self.said("Depth picture", "Tiefenbild"), index + 1, self.frame_name(scene, &view.stream_id, view.frame_index)))?);
            controls.push(self.button("previous-view", "view", (index + count - 1) % count, &self.said("Previous depth picture", "Vorheriges Tiefenbild"))?);
            controls.push(self.button("next-view", "view", (index + 1) % count, &self.said("Next depth picture", "Nächstes Tiefenbild"))?);
            controls.push(self.number("view-number", "viewNumber", &self.said("Depth picture number", "Nummer des Tiefenbilds"), index + 1, count)?);
        }
        Ok(Inspected { surface, controls })
    }

    /// 🏷️ A frame as a person names it.
    fn frame_name(self, scene: &RemodelingSnapshot, stream_id: &str, frame_index: u32) -> String {
        let name = scene.streams.iter().find(|stream| stream.id == stream_id).map_or(stream_id, |stream| if stream.name.is_empty() { &stream.id } else { &stream.name });
        format!("{name}, {} {frame_index}", self.said("frame", "Bild"))
    }

    fn matches(self, scene: &RemodelingSnapshot, choice: &InspectionChoice) -> UiAssemblyResult<Inspected> {
        let Some(stored) = match_pairs(scene).filter(|stored| !stored.pairs.is_empty()) else {
            return self.empty(self.said("Matches between pictures appear once you run the reconstruction.", "Zuordnungen zwischen Bildern erscheinen, sobald die Rekonstruktion gelaufen ist."));
        };
        let count = stored.pairs.len();
        let index = (choice.pair as usize).min(count - 1);
        let pair = &stored.pairs[index];
        let matched = pair.pixels.len() / 4;
        let close = (choice.match_number as usize).min(matched);
        let surface = match close {
            0 => self.surface(|edge| match_view(scene, pair, edge))?,
            number => self.surface(|_| zoom_view(scene, pair, number))?,
        };
        let summary = format!("{} {} / {count}: {} – {}, {matched} {}", self.said("Pair", "Paar"), index + 1, self.frame_name(scene, &pair.first.stream_id, pair.first.frame_index), self.frame_name(scene, &pair.second.stream_id, pair.second.frame_index), self.said("correspondences", "Zuordnungen"));
        let mut controls = vec![
            self.note("pair", summary)?,
            self.button("previous-pair", "pair", (index + count - 1) % count, &self.said("Previous pair", "Vorheriges Paar"))?,
            self.button("next-pair", "pair", (index + 1) % count, &self.said("Next pair", "Nächstes Paar"))?,
            self.number("pair-number", "pairNumber", &self.said("Pair number", "Nummer des Paars"), index + 1, count)?,
        ];
        if matched > 0 && close == 0 {
            controls.push(self.button("zoom", "match", 1, &self.said("Zoom into a match", "In eine Zuordnung hineinzoomen"))?);
        } else if matched > 0 {
            controls.push(self.note("match", self.said(&format!("Match {close} of {matched} at full size, marked in both pictures."), &format!("Zuordnung {close} von {matched} in voller Größe, in beiden Bildern markiert.")))?);
            controls.push(self.button("previous-match", "match", (close + matched - 2) % matched + 1, &self.said("Previous match", "Vorherige Zuordnung"))?);
            controls.push(self.button("next-match", "match", close % matched + 1, &self.said("Next match", "Nächste Zuordnung"))?);
            controls.push(self.number("match-number", "match", &self.said("Match number", "Nummer der Zuordnung"), close, matched)?);
            controls.push(self.button("whole", "match", 0, &self.said("Show the whole pictures", "Ganze Bilder zeigen"))?);
        }
        Ok(Inspected { surface, controls })
    }
}
