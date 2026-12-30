//! 🧭️ Writes the IFC4 catalogue library straight from the borrowed catalogue: a `Copy` cursor, no allocation, byte for byte the batch export. https://standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2_TC1/EXPRESS/IFC4.exp

use super::properties::{Scalar, dictionary_guid, dimensional_si, scalar_of};
use super::{IFC_IDENTIFIER_BYTES, IFC_TEXT_BYTES, IfcLibraryError, global_digits, input_limit, label_text, stream::{FOOTER, HEADER}};
use semio_s_artifact_norm_iso16757_model::CatalogueValue;
use semio_s_artifact_norm_iso16757_model::part_1::{Catalogue, Product, ProductSeries, PropertyDefinition};
use std::{cmp::Ordering, fmt::{self, Write}};

const PROJECT: u64 = 1;
const LIBRARY: u64 = 2;
const DICTIONARY: u64 = 7;

/// 🗂️ One order of source rows the walk reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfcOrder { Classes, Series, Definitions, Products, Documents, Members, Identifiers }

impl IfcOrder {
    /// 📥️ The orders by identifier, needed before the catalogue is checked.
    pub const SOURCE: [Self; 5] = [Self::Classes, Self::Series, Self::Definitions, Self::Products, Self::Documents];
    /// 🔗️ The orders that read other orders, needed after the catalogue is checked.
    pub const DERIVED: [Self; 2] = [Self::Members, Self::Identifiers];

    /// 📏️ The number of source rows in this order.
    pub fn extent(self, catalogue: &Catalogue) -> usize {
        match self {
            Self::Classes => catalogue.product_classes.len(),
            Self::Series => catalogue.product_series.len(),
            Self::Definitions | Self::Identifiers => catalogue.property_definitions.len(),
            Self::Products | Self::Members => catalogue.products.len(),
            Self::Documents => catalogue.descriptive_objects.len(),
        }
    }

    /// ⚖️ Compares two source rows; rows with equal keys keep their source order.
    pub fn compare(self, catalogue: &Catalogue, orders: &impl IfcCatalogueOrders, left: usize, right: usize) -> Ordering {
        let view = View { catalogue, orders };
        match self {
            Self::Members => view.class_of(left).cmp(&view.class_of(right)).then_with(|| view.id(Self::Products, left).cmp(view.id(Self::Products, right))),
            Self::Identifiers => {
                let key = |row| { let identifier = view.identifier(&catalogue.property_definitions[row]); (identifier.is_none(), identifier) };
                key(left).cmp(&key(right))
            }
            _ => view.id(self, left).cmp(view.id(self, right)),
        }.then(left.cmp(&right))
    }
}

/// 📇️ The funded orders and entity numbers a caller lends to the walk.
pub trait IfcCatalogueOrders {
    /// 🔢️ The source row at one rank.
    fn row(&self, order: IfcOrder, rank: usize) -> Option<usize>;
    /// 🔢️ The published entity number of one product row.
    fn product_entity(&self, product: usize) -> Option<u64>;
    /// 🔢️ The published entity number of the dictionary reference first ranked here.
    fn reference_entity(&self, rank: usize) -> Option<u64>;
}

/// 📝️ An entity number the caller has to publish before the walk goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfcNote { Product { product: usize, entity: u64 }, Reference { rank: usize, entity: u64 } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Rows, Limits, Header, Context, Documents, Classes, Products, Memberships, Declaration, Footer, Complete }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part { Shared, Explicit, Select, Emit, Open, Items, Close, Type }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick { Shared(usize), Explicit(usize) }

/// 🧭️ The whole position of one catalogue export.
#[derive(Clone, Copy, Debug)]
pub struct IfcCatalogueWalk {
    phase: Phase,
    part: Part,
    row: usize,
    item: usize,
    scan: usize,
    offset: usize,
    entity: u64,
    first: u64,
    groups: u64,
    set: Option<u64>,
    last: Option<Pick>,
    best: Option<Pick>,
    note: Option<IfcNote>,
}

impl Default for IfcCatalogueWalk {
    fn default() -> Self {
        Self { phase: Phase::Rows, part: Part::Shared, row: 0, item: 0, scan: 0, offset: 0, entity: 0, first: 0, groups: 0, set: None, last: None, best: None, note: None }
    }
}

struct View<'a, O> { catalogue: &'a Catalogue, orders: &'a O }

impl<O> Clone for View<'_, O> { fn clone(&self) -> Self { *self } }
impl<O> Copy for View<'_, O> {}

impl<'a, O: IfcCatalogueOrders> View<'a, O> {
    fn id(self, order: IfcOrder, row: usize) -> &'a str {
        match order {
            IfcOrder::Classes => &self.catalogue.product_classes[row].id,
            IfcOrder::Series => &self.catalogue.product_series[row].id,
            IfcOrder::Definitions | IfcOrder::Identifiers => &self.catalogue.property_definitions[row].id,
            IfcOrder::Products | IfcOrder::Members => &self.catalogue.products[row].id,
            IfcOrder::Documents => &self.catalogue.descriptive_objects[row].id,
        }
    }

    fn row(self, order: IfcOrder, rank: usize) -> usize {
        self.orders.row(order, rank).expect("published IFC catalogue order")
    }

    fn lower_bound(self, order: IfcOrder, before: impl Fn(usize) -> bool) -> usize {
        let (mut low, mut high) = (0, order.extent(self.catalogue));
        while low < high {
            let middle = low + (high - low) / 2;
            if before(self.row(order, middle)) { low = middle + 1; } else { high = middle; }
        }
        low
    }

    fn find(self, order: IfcOrder, id: &str) -> Option<usize> {
        let rank = self.lower_bound(order, |row| self.id(order, row) < id);
        (rank < order.extent(self.catalogue)).then(|| self.row(order, rank)).filter(|row| self.id(order, *row) == id)
    }

    fn series_of(self, product: &Product) -> Option<&'a ProductSeries> {
        self.find(IfcOrder::Series, &product.series_id).map(|row| &self.catalogue.product_series[row])
    }

    fn class_of(self, product: usize) -> Option<&'a str> {
        self.series_of(&self.catalogue.products[product]).map(|series| series.class_id.as_str())
    }

    fn has_dictionary(self) -> bool { !self.catalogue.dictionary.id.trim().is_empty() }

    fn identifier(self, definition: &'a PropertyDefinition) -> Option<&'a str> {
        definition.dictionary_property_id.as_deref().filter(|id| self.has_dictionary() && dictionary_guid(id))
    }

    fn reference_rank(self, identifier: &str) -> usize {
        self.lower_bound(IfcOrder::Identifiers, |row| self.identifier(&self.catalogue.property_definitions[row]).is_some_and(|known| known < identifier))
    }

    fn check_row(self, at: usize) -> Result<bool, IfcLibraryError> {
        let mut row = at;
        for order in IfcOrder::SOURCE {
            let extent = order.extent(self.catalogue);
            if row >= extent { row -= extent; continue; }
            let id = self.id(order, row);
            let duplicate = || self.find(order, id) != Some(row);
            let owned = || id.to_owned();
            match order {
                IfcOrder::Classes => {
                    input_limit(id, "class ID", IFC_IDENTIFIER_BYTES)?;
                    if id.trim().is_empty() || duplicate() { return Err(IfcLibraryError::ClassId(owned())); }
                }
                IfcOrder::Series => {
                    input_limit(id, "series ID", IFC_IDENTIFIER_BYTES)?;
                    input_limit(&self.catalogue.product_series[row].class_id, "series class ID", IFC_IDENTIFIER_BYTES)?;
                    if duplicate() { return Err(IfcLibraryError::SeriesId(owned())); }
                }
                IfcOrder::Definitions => {
                    input_limit(id, "property definition ID", IFC_IDENTIFIER_BYTES)?;
                    if duplicate() { return Err(IfcLibraryError::PropertyDefinitionId(owned())); }
                }
                IfcOrder::Products => {
                    input_limit(id, "product ID", IFC_IDENTIFIER_BYTES)?;
                    input_limit(&self.catalogue.products[row].series_id, "product series ID", IFC_IDENTIFIER_BYTES)?;
                    if duplicate() { return Err(IfcLibraryError::ProductId(owned())); }
                    if self.class_of(row).and_then(|class| self.find(IfcOrder::Classes, class)).is_none() { return Err(IfcLibraryError::ProductMembership(owned())); }
                }
                _ => {
                    let document = &self.catalogue.descriptive_objects[row];
                    input_limit(id, "document ID", IFC_IDENTIFIER_BYTES)?;
                    input_limit(&document.uri, "document URI", IFC_TEXT_BYTES)?;
                    input_limit(&document.media_type, "document media type", IFC_IDENTIFIER_BYTES)?;
                    if id.trim().is_empty() || document.uri.trim().is_empty() || document.media_type.trim().is_empty() || document.language.is_some() || document.checksum.is_some() || duplicate() {
                        return Err(IfcLibraryError::Document(owned()));
                    }
                    label_text(id)?;
                    label_text(&document.media_type)?;
                }
            }
            return Ok(false);
        }
        Ok(true)
    }

    fn check_context(self) -> Result<(), IfcLibraryError> {
        let Catalogue { id, metadata, manufacturer, dictionary, .. } = self.catalogue;
        let name = &manufacturer.names.preferred.text;
        for (value, field) in [(&id.0, "catalogue ID"), (&manufacturer.id, "manufacturer ID"), (name, "manufacturer name"), (&dictionary.id, "dictionary ID"), (&dictionary.version, "dictionary version")] {
            input_limit(value, field, IFC_IDENTIFIER_BYTES)?;
        }
        label_text(&metadata.names.preferred.text)?;
        label_text(&manufacturer.id).map_err(|_| IfcLibraryError::ManufacturerId(manufacturer.id.clone()))?;
        label_text(name).map_err(|_| IfcLibraryError::ManufacturerName(name.clone()))?;
        if self.has_dictionary() {
            if !dictionary.version.trim().is_empty() { label_text(&dictionary.version)?; }
            label_text(&dictionary.id)?;
        }
        Ok(())
    }

    fn property(self, product: &'a Product, series: &'a ProductSeries, pick: Pick) -> (&'a str, &'a CatalogueValue, bool) {
        match pick {
            Pick::Shared(index) => { let (id, value) = series.shared_property_values.get_index(index).expect("shared property"); (id, value, true) }
            Pick::Explicit(index) => { let row = &product.static_properties[index]; (&row.definition_id, &row.value, row.function_id.is_none()) }
        }
    }

    fn emission(self, id: &'a str, value: &'a CatalogueValue) -> Result<Option<Emission<'a>>, IfcLibraryError> {
        let definition = self.find(IfcOrder::Definitions, id).map(|row| &self.catalogue.property_definitions[row]);
        let (unit, measure, value) = match definition.and_then(|entry| entry.unit.as_ref()) {
            Some(declared) => {
                let Some((number, measure, kind, prefix, name)) = dimensional_si(value, declared, id)? else { return Ok(None) };
                (Some((kind, prefix, name)), measure, Scalar::Real(number))
            }
            None => {
                let Some((measure, value)) = scalar_of(value, id)? else { return Ok(None) };
                (None, measure, value)
            }
        };
        let description = definition.map(|entry| entry.names.preferred.text.as_str());
        if let Some(text) = description { input_limit(text, "property description", IFC_TEXT_BYTES)?; }
        label_text(id)?;
        let reference = definition.and_then(|entry| self.identifier(entry)).map(|identifier| (self.reference_rank(identifier), identifier));
        Ok(Some(Emission { id, unit, measure, value, description, reference }))
    }
}

struct Emission<'a> {
    id: &'a str,
    unit: Option<(&'static str, Option<&'static str>, &'static str)>,
    measure: &'static str,
    value: Scalar<'a>,
    description: Option<&'a str>,
    reference: Option<(usize, &'a str)>,
}

impl Emission<'_> {
    fn property(&self, before: u64) -> u64 { before + u64::from(self.unit.is_some()) + 1 }

    fn write(&self, before: u64, known: Option<u64>, out: &mut Window<'_>) -> fmt::Result {
        let property = self.property(before);
        if let Some((kind, prefix, name)) = self.unit {
            write!(out, "#{}=IFCSIUNIT(*,.{kind}.,", before + 1)?;
            match prefix { Some(prefix) => write!(out, ".{prefix}.")?, None => out.write_char('$')? }
            writeln!(out, ",.{name}.);")?;
        }
        write!(out, "#{property}=IFCPROPERTYSINGLEVALUE({},{},{}({}),", Text(self.id), OptionalText(self.description), self.measure, self.value)?;
        if self.unit.is_some() { writeln!(out, "#{});", before + 1)?; } else { out.write_str("$);\n")?; }
        let Some((_, identifier)) = self.reference else { return Ok(()) };
        let reference = known.unwrap_or(property + 1);
        if known.is_none() { writeln!(out, "#{reference}=IFCLIBRARYREFERENCE($,{},$,$,$,#{DICTIONARY});", Text(identifier))?; }
        writeln!(out, "#{}=IFCEXTERNALREFERENCERELATIONSHIP($,$,#{reference},(#{property}));", property + 1 + u64::from(known.is_none()))
    }
}

/// 🔤️ A quoted Part 21 string. https://www.iso.org/standard/63141.html
struct Text<'a>(&'a str);

impl fmt::Display for Text<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let plain = |character: char| (' '..='~').contains(&character) && character != '\'' && character != '\\';
        let special = |character: char| character == '\'' || character == '\\' || plain(character);
        let mut rest = self.0;
        out.write_char('\'')?;
        while let Some(character) = rest.chars().next() {
            let end = |stop: &dyn Fn(char) -> bool| rest.find(stop).unwrap_or(rest.len());
            let taken = if plain(character) {
                let end = end(&|next| !plain(next));
                out.write_str(&rest[..end])?;
                end
            } else if character == '\'' {
                out.write_str("''")?;
                1
            } else if character == '\\' {
                out.write_str(r"\X2\005C\X0\")?;
                1
            } else {
                let end = end(&special);
                let wide = rest[..end].chars().any(|next| next as u32 > 0xffff);
                out.write_str(if wide { r"\X4\" } else { r"\X2\" })?;
                for next in rest[..end].chars() {
                    if wide { write!(out, "{:08X}", next as u32)?; } else { write!(out, "{:04X}", next as u32)?; }
                }
                out.write_str(r"\X0\")?;
                end
            };
            rest = &rest[taken..];
        }
        out.write_char('\'')
    }
}

struct OptionalText<'a>(Option<&'a str>);

impl fmt::Display for OptionalText<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 { Some(text) => Text(text).fmt(out), None => out.write_char('$') }
    }
}

struct OptionalReference(Option<u64>);

impl fmt::Display for OptionalReference {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 { Some(entity) => write!(out, "(#{entity})"), None => out.write_char('$') }
    }
}

impl fmt::Display for Scalar<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Enumeration(value) => write!(out, ".{value}."),
            Self::Integer(value) => write!(out, "{value}"),
            Self::Real(value) => { write!(out, "{value}")?; if value.fract() == 0.0 { out.write_char('.')?; } Ok(()) }
            Self::Text(value) => Text(value).fmt(out),
        }
    }
}

/// 🪟️ Keeps the part of one piece that lies behind the offset and fits the page.
struct Window<'p> { skip: usize, page: &'p mut [u8], len: usize }

impl Write for Window<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let skipped = self.skip.min(text.len());
        self.skip -= skipped;
        let rest = &text.as_bytes()[skipped..];
        let taken = rest.len().min(self.page.len() - self.len);
        self.page[self.len..self.len + taken].copy_from_slice(&rest[..taken]);
        self.len += taken;
        if taken == rest.len() { Ok(()) } else { Err(fmt::Error) }
    }
}

impl IfcCatalogueWalk {
    /// ✅️ Whether every catalogue row passed the export checks, so the derived orders can be built.
    pub fn is_checked(&self) -> bool { self.phase != Phase::Rows }

    /// 🏁️ Whether the last byte has been written.
    pub fn is_complete(&self) -> bool { self.phase == Phase::Complete }

    /// 📝️ The entity number waiting to be published.
    pub fn note(&self) -> Option<IfcNote> { self.note }

    /// 📬️ Lets the walk go on after the caller has published the waiting number.
    pub fn accept_note(&mut self) { self.note = None; }

    /// ⏭️ Performs at most `work` small actions, writes into `page` and returns the number of bytes; stops at a full page, a waiting note, the end of the checks and the end of the file.
    pub fn write(&mut self, catalogue: &Catalogue, orders: &impl IfcCatalogueOrders, page: &mut [u8], work: usize) -> Result<usize, IfcLibraryError> {
        self.write_progress(catalogue, orders, page, work).map_err(|(error, _)| error)
    }

    /// 📏️ Returns any completed prefix with the original error if a later action refuses.
    pub fn write_progress(&mut self, catalogue: &Catalogue, orders: &impl IfcCatalogueOrders, page: &mut [u8], work: usize) -> Result<usize, (IfcLibraryError, usize)> {
        let view = View { catalogue, orders };
        let checked = self.is_checked();
        let mut written = 0;
        for _ in 0..work {
            if written == page.len() || self.note.is_some() || self.is_complete() || self.is_checked() != checked { break; }
            written += self.act(view, &mut page[written..]).map_err(|error| (error, written))?;
        }
        Ok(written)
    }

    fn piece(&mut self, page: &mut [u8], render: impl FnOnce(&mut Window<'_>) -> fmt::Result) -> (usize, bool) {
        let mut window = Window { skip: self.offset, page, len: 0 };
        let done = render(&mut window).is_ok();
        let written = window.len;
        self.offset = if done { 0 } else { self.offset + written };
        (written, done)
    }

    fn enter(&mut self, phase: Phase, part: Part) {
        self.phase = phase;
        self.part = part;
        self.row = 0;
        self.item = 0;
    }

    fn act(&mut self, view: View<'_, impl IfcCatalogueOrders>, page: &mut [u8]) -> Result<usize, IfcLibraryError> {
        let catalogue = view.catalogue;
        let root = |role, id| Digits(global_digits(&catalogue.id.0, role, id));
        match self.phase {
            Phase::Rows => {
                if view.check_row(self.row)? { self.enter(Phase::Limits, Part::Open); } else { self.row += 1; }
                Ok(0)
            }
            Phase::Limits => {
                view.check_context()?;
                self.enter(Phase::Header, Part::Open);
                Ok(0)
            }
            Phase::Header => {
                let (written, done) = self.piece(page, |out| out.write_str(HEADER));
                if done { self.enter(Phase::Context, Part::Open); }
                Ok(written)
            }
            Phase::Context => {
                let (row, records) = (self.row, if view.has_dictionary() { 8 } else { 6 });
                let (written, done) = self.piece(page, |out| context(view, row, out));
                if done {
                    self.row += 1;
                    self.entity += 1;
                    if self.row == records { self.enter(Phase::Documents, Part::Open); }
                }
                Ok(written)
            }
            Phase::Documents => {
                let Some(row) = view.orders.row(IfcOrder::Documents, self.row).filter(|_| self.row < catalogue.descriptive_objects.len()) else {
                    self.groups = self.entity;
                    self.enter(Phase::Classes, Part::Open);
                    return Ok(0);
                };
                let document = &catalogue.descriptive_objects[row];
                let info = self.entity + 1;
                let (written, done) = self.piece(page, |out| {
                    let id = Text(&document.id);
                    writeln!(out, "#{info}=IFCDOCUMENTINFORMATION({id},{id},$,$,$,$,$,$,$,$,$,$,{},$,$,$,$);", Text(&document.media_type))?;
                    writeln!(out, "#{}=IFCDOCUMENTREFERENCE({},{id},$,$,#{info});", info + 1, Text(&document.uri))?;
                    writeln!(out, "#{}=IFCRELASSOCIATESDOCUMENT('{}',$,$,$,(#{LIBRARY}),#{});", info + 2, root("document", &document.id), info + 1)
                });
                if done { self.entity += 3; self.row += 1; }
                Ok(written)
            }
            Phase::Classes => {
                if self.row == catalogue.product_classes.len() { self.enter(Phase::Products, Part::Shared); return Ok(0); }
                let class = &catalogue.product_classes[view.row(IfcOrder::Classes, self.row)];
                label_text(&class.names.preferred.text)?;
                let entity = self.entity + 1;
                let (written, done) = self.piece(page, |out| writeln!(out, "#{entity}=IFCGROUP('{}',$,{},{},$);", root("class", &class.id), Text(&class.names.preferred.text), Text(&class.id)));
                if done { self.entity = entity; self.row += 1; }
                Ok(written)
            }
            Phase::Products => self.product(view, page),
            Phase::Memberships => {
                if self.row == catalogue.product_classes.len() { self.enter(Phase::Declaration, Part::Open); return Ok(0); }
                let class = view.id(IfcOrder::Classes, view.row(IfcOrder::Classes, self.row));
                let member = (self.item < catalogue.products.len()).then(|| view.row(IfcOrder::Members, self.item)).filter(|row| view.class_of(*row) == Some(class));
                let (entity, group) = (self.entity + 1, self.groups + 1 + self.row as u64);
                match (self.part, member) {
                    (Part::Open, None) => { self.row += 1; Ok(0) }
                    (Part::Open, Some(row)) => {
                        let first = view.orders.product_entity(row).expect("published IFC product");
                        let (written, done) = self.piece(page, |out| write!(out, "#{entity}=IFCRELASSIGNSTOGROUP('{}',$,$,$,(#{first}", root("membership", class)));
                        if done { self.item += 1; self.part = Part::Items; }
                        Ok(written)
                    }
                    (_, Some(row)) => {
                        let next = view.orders.product_entity(row).expect("published IFC product");
                        let (written, done) = self.piece(page, |out| write!(out, ",#{next}"));
                        if done { self.item += 1; }
                        Ok(written)
                    }
                    (_, None) => {
                        let (written, done) = self.piece(page, |out| writeln!(out, "),$,#{group});"));
                        if done { self.entity = entity; self.row += 1; self.part = Part::Open; }
                        Ok(written)
                    }
                }
            }
            Phase::Declaration => {
                let (classes, products) = (catalogue.product_classes.len(), catalogue.products.len());
                if classes + products == 0 { self.enter(Phase::Footer, Part::Open); return Ok(0); }
                let entity = self.entity + 1;
                match self.part {
                    Part::Open => {
                        let (written, done) = self.piece(page, |out| write!(out, "#{entity}=IFCRELDECLARES('{}',$,$,$,#{LIBRARY},(", root("declaration", "")));
                        if done { self.part = Part::Items; }
                        Ok(written)
                    }
                    _ if self.item < classes + products => {
                        let item = self.item;
                        let member = if item < classes { self.groups + 1 + item as u64 } else { view.orders.product_entity(view.row(IfcOrder::Products, item - classes)).expect("published IFC product") };
                        let (written, done) = self.piece(page, |out| { if item != 0 { out.write_char(',')?; } write!(out, "#{member}") });
                        if done { self.item += 1; }
                        Ok(written)
                    }
                    _ => {
                        let (written, done) = self.piece(page, |out| out.write_str("));\n"));
                        if done { self.entity = entity; self.enter(Phase::Footer, Part::Open); }
                        Ok(written)
                    }
                }
            }
            Phase::Footer => {
                let (written, done) = self.piece(page, |out| out.write_str(FOOTER));
                if done { self.phase = Phase::Complete; }
                Ok(written)
            }
            Phase::Complete => Ok(0),
        }
    }

    fn select(&mut self) {
        self.part = Part::Select;
        self.scan = 0;
        self.best = None;
    }

    fn product(&mut self, view: View<'_, impl IfcCatalogueOrders>, page: &mut [u8]) -> Result<usize, IfcLibraryError> {
        let catalogue = view.catalogue;
        if self.row == catalogue.products.len() { self.enter(Phase::Memberships, Part::Open); return Ok(0); }
        let row = view.row(IfcOrder::Products, self.row);
        let product = &catalogue.products[row];
        let series = view.series_of(product).expect("checked IFC product series");
        let (shared, explicit) = (series.shared_property_values.len(), product.static_properties.len());
        match self.part {
            Part::Shared => {
                if let Some((id, _)) = series.shared_property_values.get_index(self.item) {
                    input_limit(id, "shared property ID", IFC_IDENTIFIER_BYTES)?;
                    self.item += 1;
                } else {
                    (self.part, self.item, self.scan) = (Part::Explicit, 0, 0);
                }
                Ok(0)
            }
            Part::Explicit => {
                if let Some(property) = product.static_properties.get(self.item) {
                    let id = &property.definition_id;
                    if self.scan == 0 { input_limit(id, "static property ID", IFC_IDENTIFIER_BYTES)?; }
                    if self.scan == self.item {
                        (self.item, self.scan) = (self.item + 1, 0);
                    } else {
                        if &product.static_properties[self.scan].definition_id == id { return Err(IfcLibraryError::PropertyValue(id.clone())); }
                        self.scan += 1;
                    }
                } else {
                    (self.item, self.first, self.set, self.last) = (0, self.entity, None, None);
                    self.select();
                }
                Ok(0)
            }
            Part::Select => {
                if self.scan < shared + explicit {
                    let pick = if self.scan < shared { Pick::Shared(self.scan) } else { Pick::Explicit(self.scan - shared) };
                    self.scan += 1;
                    let id = |pick| view.property(product, series, pick).0;
                    if self.last.is_none_or(|last| id(pick) > id(last)) && self.best.is_none_or(|best| id(pick) <= id(best)) { self.best = Some(pick); }
                    return Ok(0);
                }
                let Some(best) = self.best else {
                    self.part = match self.set {
                        None if self.item == 0 => Part::Type,
                        None => { (self.set, self.entity) = (Some(self.entity + 1), self.entity + 1); self.item = 0; Part::Open }
                        Some(_) => Part::Close,
                    };
                    return Ok(0);
                };
                if view.property(product, series, best).2 { self.part = Part::Emit; } else { self.last = Some(best); self.select(); }
                Ok(0)
            }
            Part::Emit => {
                let best = self.best.expect("selected IFC property");
                let (id, value, _) = view.property(product, series, best);
                let Some(emission) = view.emission(id, value)? else {
                    self.last = Some(best);
                    self.select();
                    return Ok(0);
                };
                let known = emission.reference.and_then(|(rank, _)| view.orders.reference_entity(rank));
                if self.set.is_some() {
                    let property = emission.property(self.first);
                    let separated = self.item != 0;
                    let (written, done) = self.piece(page, |out| { if separated { out.write_char(',')?; } write!(out, "#{property}") });
                    if done {
                        self.first = property + match emission.reference { None => 0, Some(_) if known == Some(property + 1) => 2, Some(_) => 1 };
                        self.item += 1;
                        self.last = Some(best);
                        self.select();
                    }
                    return Ok(written);
                }
                let before = self.entity;
                let (written, done) = self.piece(page, |out| emission.write(before, known, out));
                if done {
                    let property = emission.property(before);
                    self.entity = property;
                    if let Some((rank, _)) = emission.reference {
                        self.entity += 1 + u64::from(known.is_none());
                        if known.is_none() { self.note = Some(IfcNote::Reference { rank, entity: property + 1 }); }
                    }
                    self.item += 1;
                    self.last = Some(best);
                    self.select();
                }
                Ok(written)
            }
            Part::Open => {
                let set = self.set.expect("IFC property set");
                let id = Digits(global_digits(&catalogue.id.0, "scalar-properties", &product.id));
                let (written, done) = self.piece(page, |out| write!(out, "#{set}=IFCPROPERTYSET('{id}',$,'Catalogue properties',$,("));
                if done { self.last = None; self.select(); }
                Ok(written)
            }
            Part::Items | Part::Close => {
                let (written, done) = self.piece(page, |out| out.write_str("));\n"));
                if done { self.part = Part::Type; }
                Ok(written)
            }
            Part::Type => {
                label_text(&product.names.preferred.text)?;
                label_text(&product.id)?;
                let (entity, set) = (self.entity + 1, self.set);
                let id = Digits(global_digits(&catalogue.id.0, "product", &product.id));
                let (written, done) = self.piece(page, |out| {
                    writeln!(out, "#{entity}=IFCBUILDINGELEMENTPROXYTYPE('{id}',$,{},$,$,{},$,{},$,.NOTDEFINED.);", Text(&product.names.preferred.text), OptionalReference(set), Text(&product.id))
                });
                if done {
                    self.entity = entity;
                    self.note = Some(IfcNote::Product { product: row, entity });
                    (self.row, self.item, self.part) = (self.row + 1, 0, Part::Shared);
                }
                Ok(written)
            }
        }
    }
}

struct Digits([u8; 22]);

impl fmt::Display for Digits {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result { out.write_str(std::str::from_utf8(&self.0).map_err(|_| fmt::Error)?) }
}

fn context(view: View<'_, impl IfcCatalogueOrders>, row: usize, out: &mut Window<'_>) -> fmt::Result {
    let Catalogue { id, metadata, manufacturer, dictionary, .. } = view.catalogue;
    let root = |role, key| Digits(global_digits(&id.0, role, key));
    let entity = row + 1;
    match row {
        0 | 1 => {
            let (name, role) = if row == 0 { ("IFCPROJECT", "project") } else { ("IFCPROJECTLIBRARY", "library") };
            writeln!(out, "#{entity}={name}('{}',$,{},{},$,$,$,$,$);", root(role, ""), Text(&metadata.names.preferred.text), Text(&id.0))
        }
        2 => writeln!(out, "#{entity}=IFCACTORROLE(.MANUFACTURER.,$,$);"),
        3 => writeln!(out, "#{entity}=IFCORGANIZATION({},{},$,(#3),$);", Text(&manufacturer.id), Text(&manufacturer.names.preferred.text)),
        4 => writeln!(out, "#{entity}=IFCACTOR('{}',$,$,$,$,#4);", root("manufacturer", &manufacturer.id)),
        5 => writeln!(out, "#{entity}=IFCRELDECLARES('{}',$,$,$,#{PROJECT},(#{LIBRARY},#5));", root("project-declaration", "")),
        6 => writeln!(out, "#{entity}=IFCLIBRARYINFORMATION({},{},$,$,$,$);", Text(&dictionary.id), OptionalText(Some(dictionary.version.as_str()).filter(|version| !version.trim().is_empty()))),
        _ => writeln!(out, "#{entity}=IFCRELASSOCIATESLIBRARY('{}',$,$,$,(#{LIBRARY}),#{DICTIONARY});", root("dictionary", &dictionary.id)),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🧭️walk.rs"]
mod tests;
