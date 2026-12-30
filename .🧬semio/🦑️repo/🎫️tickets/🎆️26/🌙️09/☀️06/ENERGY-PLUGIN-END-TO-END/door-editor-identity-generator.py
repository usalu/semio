from pathlib import Path
from difflib import unified_diff
root=Path.cwd();ticket=Path(__file__).parent
editor=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
gestures=editor/"🎭️modes/✏️edit/🪟️windows/🧊️model/🧵️gestures"
patch=[]
def edit(path,changes):
 old=(root/path).read_text();new=old
 for a,b in changes:
  assert new.count(a)==1,(str(path),a[:80],new.count(a));new=new.replace(a,b,1)
 patch.extend(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
key='/// 🪪️ A document opening identity is its family and entity ID.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum OpeningKey { Window(u32), Door(u32) }\nimpl OpeningKey {\n    pub fn of(opening: &Aperture) -> Self {\n        match opening.kind { ApertureKind::Window => Self::Window(opening.id), ApertureKind::Door => Self::Door(opening.id) }\n    }\n    pub fn id(self) -> u32 { match self { Self::Window(id) | Self::Door(id) => id } }\n    pub fn compound_kind(self) -> CompoundOpeningKind { match self { Self::Window(_) => CompoundOpeningKind::Window, Self::Door(_) => CompoundOpeningKind::Door } }\n    pub fn parse(text: &str) -> Option<Self> {\n        let (family, id) = text.split_once(\':\')?;\n        let id = id.parse::<u32>().ok()?;\n        if id >= super::building::NEW_ID { return None; }\n        match family { "window" => Some(Self::Window(id)), "door" => Some(Self::Door(id)), _ => None }\n    }\n}\n\n'
edit(gestures/"🚪️doors/🦀️.rs",[("/// 🕳️ What an opening is;",key+"/// 🕳️ What an opening is;")])
edit(gestures/"🏗️building/🦀️.rs",[
 ("use super::geometry::{", "use super::doors::{ApertureKind, OpeningKey};\nuse super::geometry::{"),
 ("pub struct Aperture {\n    pub id: u32,", "pub struct Aperture {\n    pub kind: ApertureKind,\n    pub id: u32,"),
 ("    RemoveWindow(u32),\n    Rehost { window: u32, surface: u32 },\n    Window { id: u32,", "    RemoveWindow(OpeningKey),\n    Rehost { window: OpeningKey, surface: u32 },\n    Window { id: OpeningKey,"),
 ("Some(Aperture { id: window.id.0,", "Some(Aperture { kind: ApertureKind::Window, id: window.id.0,"),
 ("        let apertures = model\n            .fenestrations()", "        let mut apertures: Vec<Aperture> = model\n            .fenestrations()"),
 ("            .collect();\n        Self { zones, faces, apertures", "            .collect();\n        apertures.extend(super::doors::read(model, &faces));\n        Self { zones, faces, apertures"),
 ("    /// 🪟️ The windows of one face.", "    /// 🔎️ An opening by family and identity.\n    pub fn aperture_key(&self, key: OpeningKey) -> Option<&Aperture> { self.apertures.iter().find(|row| OpeningKey::of(row) == key) }\n    /// 🪟️ The windows of one face."),
 ("before.aperture(window.id).is_none_or(|old| old.ring != window.ring || old.surface != window.surface)", "before.aperture_key(OpeningKey::of(window)).is_none_or(|old| old.ring != window.ring || old.surface != window.surface)"),
 ("other.id != window.id && other.authored", "OpeningKey::of(other) != OpeningKey::of(window) && other.authored"),
 ("self.aperture(window.id).is_none()).map(|window| Edit::RemoveWindow(window.id))", "self.aperture_key(OpeningKey::of(window)).is_none()).map(|window| Edit::RemoveWindow(OpeningKey::of(window)))"),
 ("match before.aperture(window.id) {", "match before.aperture_key(OpeningKey::of(window)) {"),
 ("Edit::Rehost { window: window.id, surface:", "Edit::Rehost { window: OpeningKey::of(window), surface:"),
 ("Edit::Window { id: window.id, ring:", "Edit::Window { id: OpeningKey::of(window), ring:"),
 ("if window.authored && (old.ring != window.ring || old.area != window.area || old.height != window.height || old.sill != window.sill) {", "if (window.authored && (old.ring != window.ring || !old.authored)) || old.area != window.area || old.height != window.height || old.sill != window.sill {"),
])
edit(gestures/"🛠️plan/🦀️.rs",[("after.apertures.push(Aperture { id, surface: wall,", "after.apertures.push(Aperture { kind: super::doors::ApertureKind::Window, id, surface: wall,")])
edit(gestures/"🛠️plan/🗺️arrange/🦀️.rs",[
 ("    pub windows: Vec<(u32, u32)>,", "    pub openings: Vec<(super::super::doors::OpeningKey, super::super::doors::OpeningKey)>,"),
 ("                after.windows.push((copy, window.id));", "                let key = super::super::doors::OpeningKey::of(window);\n                let copy_key = match key { super::super::doors::OpeningKey::Window(_) => super::super::doors::OpeningKey::Window(copy), super::super::doors::OpeningKey::Door(_) => super::super::doors::OpeningKey::Door(copy) };\n                after.openings.push((copy_key, key));"),
 ("zones: Vec::new(), windows: Vec::new(), paired:", "zones: Vec::new(), openings: Vec::new(), paired:"),
])
(ticket/"door-editor-identity-draft.patch").write_text("".join(patch))
