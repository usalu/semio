//! 🎨️ The material colours of an IFC file as surface styles: [`apply`] writes, per material, an `IfcMaterialDefinitionRepresentation` whose `IfcStyledItem` carries an `IfcSurfaceStyle` with its `IfcColourRgb`
//! (IFC 2x3 through an `IfcPresentationStyleAssignment`, IFC4 and IFC 4.3 directly) and styles the body items of every product by its material; [`read`] gives the colour of every `IfcMaterial` of a file back,
//! from that representation or else from the styled body items of the products made of it. Both work on the Part-21 document alone.
//! 📎 https://standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2_TC1/HTML/schema/ifcpresentationappearanceresource/lexical/ifcsurfacestyle.htm

use semio_s_artifact_stdio_contract::part21::{Part21Decimal, Part21Document, Part21Instance, Part21Value};
use std::collections::{BTreeMap, BTreeSet};

/// 📏️ The deepest chain of styles, material selects and mapped items that is followed.
const DEPTH: u8 = 8;

/// 🎨️ The colour of one written material: its `IfcMaterial` instance, its name and its red, green and blue from zero to one.
#[derive(Clone, Debug, PartialEq)]
pub struct Colour {
    pub material: u64,
    pub name: String,
    pub rgb: [f64; 3],
}

/// 🗂️ The instances of a document by id, with the material and the type of every object.
struct Graph<'a> {
    by_id: BTreeMap<u64, &'a Part21Instance>,
    materials: BTreeMap<u64, u64>,
    types: BTreeMap<u64, u64>,
}

fn refs(value: Option<&Part21Value>) -> Vec<u64> {
    value.and_then(Part21Value::as_list).unwrap_or_default().iter().filter_map(Part21Value::as_ref_id).collect()
}

fn single(args: &[Part21Value], at: usize) -> Option<u64> {
    args.get(at).and_then(Part21Value::as_ref_id)
}

impl<'a> Graph<'a> {
    fn new(document: &'a Part21Document) -> Self {
        let mut graph = Self { by_id: BTreeMap::new(), materials: BTreeMap::new(), types: BTreeMap::new() };
        for instance in &document.instances {
            graph.by_id.insert(instance.id, instance);
            let Some((name, args)) = instance.primary() else { continue };
            let target = match name.to_ascii_uppercase().as_str() {
                "IFCRELASSOCIATESMATERIAL" => &mut graph.materials,
                "IFCRELDEFINESBYTYPE" => &mut graph.types,
                _ => continue,
            };
            if let Some(relating) = single(args, 5) {
                target.extend(refs(args.get(4)).into_iter().map(|object| (object, relating)));
            }
        }
        graph
    }

    fn entity(&self, id: u64) -> Option<(&'a str, &'a [Part21Value])> {
        self.by_id.get(&id).and_then(|instance| instance.primary()).map(|(name, args)| (name, args.as_slice()))
    }

    fn args(&self, id: u64, entity: &str) -> Option<&'a [Part21Value]> {
        self.entity(id).filter(|(name, _)| name.eq_ignore_ascii_case(entity)).map(|(_, args)| args)
    }

    /// 🧱️ The objects that are made of a material, themselves or through their type.
    fn made(&self) -> BTreeMap<u64, u64> {
        let mut made = self.materials.clone();
        for (object, kind) in &self.types {
            if let Some(material) = self.materials.get(kind) {
                made.entry(*object).or_insert(*material);
            }
        }
        made
    }

    /// 🧱️ The `IfcMaterial`s a material select stands for, outermost first.
    fn leaves(&self, select: u64, depth: u8, found: &mut Vec<u64>) {
        let Some((name, args)) = self.entity(select).filter(|_| depth < DEPTH) else { return };
        let next = match name.to_ascii_uppercase().as_str() {
            "IFCMATERIAL" => {
                found.push(select);
                return;
            }
            "IFCMATERIALLAYERSETUSAGE" | "IFCMATERIALLAYER" => single(args, 0).into_iter().collect(),
            "IFCMATERIALLAYERSET" | "IFCMATERIALLIST" => refs(args.first()),
            _ => Vec::new(),
        };
        next.into_iter().for_each(|id| self.leaves(id, depth + 1, found));
    }

    /// 🧊️ The items of the `Body` representations of a product, mapped items resolved to the items they map.
    fn body_items(&self, object: u64) -> Vec<u64> {
        let shape = self.entity(object).and_then(|(_, args)| single(args, 6)).and_then(|id| self.args(id, "IFCPRODUCTDEFINITIONSHAPE"));
        let mut items = Vec::new();
        for representation in refs(shape.and_then(|args| args.get(2))) {
            let Some(args) = self.args(representation, "IFCSHAPEREPRESENTATION") else { continue };
            if args.get(1).and_then(Part21Value::as_str) == Some("Body") {
                refs(args.get(3)).into_iter().for_each(|item| self.unmapped(item, 0, &mut items));
            }
        }
        items
    }

    fn unmapped(&self, item: u64, depth: u8, items: &mut Vec<u64>) {
        let Some(args) = self.args(item, "IFCMAPPEDITEM") else {
            items.push(item);
            return;
        };
        let mapped = single(args, 0).and_then(|source| self.args(source, "IFCREPRESENTATIONMAP")).and_then(|map| single(map, 1)).and_then(|id| self.args(id, "IFCSHAPEREPRESENTATION"));
        if depth < DEPTH {
            refs(mapped.and_then(|args| args.get(3))).into_iter().for_each(|next| self.unmapped(next, depth + 1, items));
        }
    }

    /// 🎨️ The surface colour a style select leads to.
    fn colour(&self, style: u64, depth: u8) -> Option<[f64; 3]> {
        let (name, args) = self.entity(style).filter(|_| depth < DEPTH)?;
        let next = match name.to_ascii_uppercase().as_str() {
            "IFCPRESENTATIONSTYLEASSIGNMENT" => refs(args.first()),
            "IFCSURFACESTYLE" => refs(args.get(2)),
            "IFCSURFACESTYLESHADING" | "IFCSURFACESTYLERENDERING" => single(args, 0).into_iter().collect(),
            "IFCCOLOURRGB" => {
                let channel = |at: usize| args.get(at).and_then(Part21Value::as_real);
                return Some([channel(1)?, channel(2)?, channel(3)?]);
            }
            _ => Vec::new(),
        };
        next.into_iter().find_map(|id| self.colour(id, depth + 1))
    }

    fn styled_colour(&self, styled: u64) -> Option<[f64; 3]> {
        let args = self.args(styled, "IFCSTYLEDITEM")?;
        refs(args.get(1)).into_iter().find_map(|style| self.colour(style, 0))
    }
}

/// 🔎️ The colour of every `IfcMaterial` of `document` that carries one: its material definition representation first, else the styled body items of the first product made of it (a layered material gives its outermost layer).
pub fn read(document: &Part21Document) -> BTreeMap<u64, [f64; 3]> {
    let graph = Graph::new(document);
    let mut colours = BTreeMap::new();
    let mut items = BTreeMap::new();
    for instance in &document.instances {
        let Some((name, args)) = instance.primary() else { continue };
        if name.eq_ignore_ascii_case("IFCMATERIALDEFINITIONREPRESENTATION") {
            let colour = refs(args.get(2)).into_iter().filter_map(|representation| graph.args(representation, "IFCSTYLEDREPRESENTATION")).flat_map(|representation| refs(representation.get(3))).find_map(|styled| graph.styled_colour(styled));
            if let (Some(material), Some(colour)) = (single(args, 3), colour) {
                colours.entry(material).or_insert(colour);
            }
        } else if name.eq_ignore_ascii_case("IFCSTYLEDITEM") {
            if let (Some(item), Some(colour)) = (single(args, 0), graph.styled_colour(instance.id)) {
                items.entry(item).or_insert(colour);
            }
        }
    }
    for (object, select) in graph.made() {
        let mut materials = Vec::new();
        graph.leaves(select, 0, &mut materials);
        let Some(material) = materials.first().copied() else { continue };
        if let Some(colour) = graph.body_items(object).into_iter().find_map(|item| items.get(&item).copied()) {
            colours.entry(material).or_insert(colour);
        }
    }
    colours
}

/// ✍️ The instances being appended after the last id of a document.
struct Appended {
    next: u64,
    instances: Vec<Part21Instance>,
}

impl Appended {
    fn add(&mut self, entity: &str, args: Vec<Part21Value>) -> u64 {
        let id = self.next;
        self.next += 1;
        self.instances.push(Part21Instance { id, entities: vec![(entity.to_string(), args)] });
        id
    }
}

fn real(value: f64) -> Part21Value {
    let value = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
    Part21Value::Real(Part21Decimal::from_f64((value * 1e9).round() / 1e9))
}

fn list(id: u64) -> Part21Value {
    Part21Value::List(vec![Part21Value::Ref(id)])
}

/// 🖌️ Appends the styles of `colours` to `document`; `modern` selects the IFC4 and IFC 4.3 shapes. An item that is already styled keeps its style, and a product without a coloured material keeps none.
pub fn apply(document: &mut Part21Document, modern: bool, colours: &[Colour]) {
    let mut appended = Appended { next: document.next_id(), instances: Vec::new() };
    let graph = Graph::new(document);
    let context = document.instances.iter().find(|instance| instance.is_type("IFCGEOMETRICREPRESENTATIONCONTEXT")).map(|instance| instance.id);
    let mut styles = BTreeMap::new();
    for colour in colours {
        let [r, g, b] = colour.rgb;
        let rgb = appended.add("IFCCOLOURRGB", vec![Part21Value::Unset, real(r), real(g), real(b)]);
        let mut shading = vec![Part21Value::Ref(rgb)];
        if modern {
            shading.push(real(0.0));
        }
        let shading = appended.add("IFCSURFACESTYLESHADING", shading);
        let surface = appended.add("IFCSURFACESTYLE", vec![Part21Value::Str(colour.name.clone()), Part21Value::Enum("BOTH".to_string()), list(shading)]);
        let style = if modern { surface } else { appended.add("IFCPRESENTATIONSTYLEASSIGNMENT", vec![list(surface)]) };
        styles.insert(colour.material, style);
        if let Some(context) = context {
            let styled = appended.add("IFCSTYLEDITEM", vec![Part21Value::Unset, list(style), Part21Value::Unset]);
            let representation = appended.add("IFCSTYLEDREPRESENTATION", vec![Part21Value::Ref(context), Part21Value::Str("Style".to_string()), Part21Value::Str("Material".to_string()), list(styled)]);
            appended.add("IFCMATERIALDEFINITIONREPRESENTATION", vec![Part21Value::Unset, Part21Value::Unset, list(representation), Part21Value::Ref(colour.material)]);
        }
    }
    let mut styled: BTreeSet<u64> = document.instances.iter().filter(|instance| instance.is_type("IFCSTYLEDITEM")).filter_map(|instance| instance.primary().and_then(|(_, args)| single(args, 0))).collect();
    for (object, select) in graph.made() {
        let mut materials = Vec::new();
        graph.leaves(select, 0, &mut materials);
        let Some(style) = materials.iter().find_map(|material| styles.get(material).copied()) else { continue };
        for item in graph.body_items(object) {
            if styled.insert(item) {
                appended.add("IFCSTYLEDITEM", vec![Part21Value::Ref(item), list(style), Part21Value::Unset]);
            }
        }
    }
    document.instances.append(&mut appended.instances);
}
