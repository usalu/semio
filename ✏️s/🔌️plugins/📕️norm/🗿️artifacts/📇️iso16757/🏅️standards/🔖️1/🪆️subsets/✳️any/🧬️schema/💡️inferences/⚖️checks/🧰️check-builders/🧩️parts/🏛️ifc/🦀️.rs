//! 🏛️ IFC4 ADD2 TC1 catalogue library projection. https://standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2_TC1/EXPRESS/IFC4.exp

use semio_framework_hash::Sha256;
use semio_s_artifact_norm_iso16757_model::part_1::Catalogue;
use semio_s_artifact_stdio_contract_part21::{Part21Builder, Part21Document, Part21Header, Part21Value as V, write_part21_header, write_part21_instance, write_part21_footer};
use std::collections::BTreeMap;

#[path = "📋️properties.rs"]
mod properties;
#[path = "📜️stream.rs"]
mod stream;
#[path = "🚫️refusals.rs"]
mod refusals;
#[path = "🧭️walk.rs"]
mod walk;
pub use refusals::{IfcLibraryError, IfcNotice, ifc_notices};
pub use walk::{IfcCatalogueOrders, IfcCatalogueWalk, IfcNote, IfcOrder};

/// 🆔 IFC compressed identifier derived from the source namespace and record key.
fn global_digits(catalogue_id: &str, role: &str, id: &str) -> [u8; 22] {
    const ALPHABET: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$";
    let mut hash = Sha256::default();
    for part in ["semio.iso16757.ifc4", catalogue_id, role, id] {
        hash.update(&(part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    let mut bytes: [u8; 16] = hash.finalize()[..16].try_into().expect("128 bits");
    bytes[6] = (bytes[6] & 0x0f) | 0x80;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let mut number = u128::from_be_bytes(bytes);
    let mut digits = [b'0'; 22];
    for digit in digits.iter_mut().rev() {
        *digit = ALPHABET[(number & 63) as usize];
        number >>= 6;
    }
    digits
}

fn global_id(catalogue_id: &str, role: &str, id: &str) -> V {
    V::Str(global_digits(catalogue_id, role, id).into_iter().map(char::from).collect())
}

/// 📏 Maximum UTF-8 bytes accepted for one exported identifier or label.
pub const IFC_IDENTIFIER_BYTES: usize = 1020;
/// 📏 Maximum UTF-8 bytes accepted for one exported scalar text or description.
pub const IFC_TEXT_BYTES: usize = 4096;

fn input_limit(value: &str, field: &'static str, maximum: usize) -> Result<(), IfcLibraryError> {
    if value.len() > maximum { Err(IfcLibraryError::InputLimit { field, maximum }) } else { Ok(()) }
}

fn label_text(name: &str) -> Result<&str, IfcLibraryError> {
    input_limit(name, "label", IFC_IDENTIFIER_BYTES)?;
    if name.trim().is_empty() || name.chars().count() > 255 {
        return Err(IfcLibraryError::Label(name.into()));
    }
    Ok(name)
}

fn label(name: &str) -> Result<V, IfcLibraryError> {
    Ok(V::Str(label_text(name)?.into()))
}

fn refs(ids: impl IntoIterator<Item = u64>) -> V {
    V::List(ids.into_iter().map(V::Ref).collect())
}

#[derive(semio_framework_value::RetireOwned)]
struct ReferenceCursor {
    ids: Vec<u64>,
    next: usize,
    values: Vec<V>,
}

impl ReferenceCursor {
    fn new(ids: Vec<u64>) -> Self { Self { ids, next: 0, values: Vec::new() } }
    fn step(&mut self) -> bool {
        let Some(id) = self.ids.get(self.next) else { return false };
        self.values.push(V::Ref(*id));
        self.next += 1;
        true
    }
    fn take_value(&mut self) -> V { V::List(std::mem::take(&mut self.values)) }
}

/// 📊 Progress through the catalogue index, measured in source rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IfcIndexProgress {
    pub processed: usize,
    pub total: usize,
    pub complete: bool,
}

/// 📚 Immutable catalogue access for borrowed and host-owned snapshot sources.
pub trait IfcCatalogueSource {
    /// 📖 Returns the same immutable catalogue for the lifetime of an export.
    fn catalogue(&self) -> &Catalogue;
}

impl IfcCatalogueSource for &Catalogue {
    fn catalogue(&self) -> &Catalogue { self }
}

impl IfcCatalogueSource for std::sync::Arc<Catalogue> {
    fn catalogue(&self) -> &Catalogue { self }
}

/// 🗂️ Incrementally indexes catalogue rows and checks product membership.
#[derive(semio_framework_value::RetireOwned)]
pub struct IfcCatalogueIndex<S: IfcCatalogueSource> {
    source: S,
    classes: BTreeMap<String, usize>,
    series: BTreeMap<String, usize>,
    products: BTreeMap<String, usize>,
    definitions: BTreeMap<String, usize>,
    documents: BTreeMap<String, usize>,
    next: usize,
    failed: bool,
}

impl<S: IfcCatalogueSource> IfcCatalogueIndex<S> {
    /// 🏗️ Starts without traversing the catalogue.
    pub fn new(source: S) -> Self {
        Self { source, classes: BTreeMap::new(), series: BTreeMap::new(), products: BTreeMap::new(), definitions: BTreeMap::new(), documents: BTreeMap::new(), next: 0, failed: false }
    }

    /// ⏭️ Processes at most `budget` rows; an error permanently stops this index.
    pub fn advance(&mut self, budget: usize) -> Result<IfcIndexProgress, IfcLibraryError> {
        let c = self.source.catalogue();
        let classes = c.product_classes.len();
        let series = classes + c.product_series.len();
        let definitions = series + c.property_definitions.len();
        let products = definitions + c.products.len();
        let total = products + c.descriptive_objects.len();
        if self.failed {
            return Err(IfcLibraryError::IndexStopped);
        }
        for _ in 0..budget.min(total - self.next) {
            let n = self.next;
            let result = (|| -> Result<(), IfcLibraryError> { if n < classes {
                let row = &c.product_classes[n];
                input_limit(&row.id, "class ID", IFC_IDENTIFIER_BYTES)?;
                if row.id.trim().is_empty() || self.classes.insert(row.id.clone(), n).is_some() { Err(IfcLibraryError::ClassId(row.id.clone())) } else { Ok(()) }
            } else if n < series {
                let i = n - classes;
                let row = &c.product_series[i];
                input_limit(&row.id, "series ID", IFC_IDENTIFIER_BYTES)?;
                input_limit(&row.class_id, "series class ID", IFC_IDENTIFIER_BYTES)?;
                if self.series.insert(row.id.clone(), i).is_some() { Err(IfcLibraryError::SeriesId(row.id.clone())) } else { Ok(()) }
            } else if n < definitions {
                let row = &c.property_definitions[n - series];
                input_limit(&row.id, "property definition ID", IFC_IDENTIFIER_BYTES)?;
                if self.definitions.insert(row.id.clone(), n - series).is_some() { Err(IfcLibraryError::PropertyDefinitionId(row.id.clone())) } else { Ok(()) }
            } else if n < products {
                let i = n - definitions;
                let row = &c.products[i];
                input_limit(&row.id, "product ID", IFC_IDENTIFIER_BYTES)?;
                input_limit(&row.series_id, "product series ID", IFC_IDENTIFIER_BYTES)?;
                if self.products.insert(row.id.clone(), i).is_some() {
                    Err(IfcLibraryError::ProductId(row.id.clone()))
                } else if self.series.get(row.series_id.as_str()).and_then(|i| self.classes.get(c.product_series[*i].class_id.as_str())).is_none() {
                    Err(IfcLibraryError::ProductMembership(row.id.clone()))
                } else { Ok(()) }
            } else {
                let i = n - products;
                let row = &c.descriptive_objects[i];
                input_limit(&row.id, "document ID", IFC_IDENTIFIER_BYTES)?;
                input_limit(&row.uri, "document URI", IFC_TEXT_BYTES)?;
                input_limit(&row.media_type, "document media type", IFC_IDENTIFIER_BYTES)?;
                if row.id.trim().is_empty() || row.uri.trim().is_empty() || row.media_type.trim().is_empty() || row.language.is_some() || row.checksum.is_some() || self.documents.insert(row.id.clone(), i).is_some() { Err(IfcLibraryError::Document(row.id.clone())) } else { label(&row.id)?; label(&row.media_type)?; Ok(()) }
            } })();
            if let Err(error) = result {
                self.failed = true;
                return Err(error);
            }
            self.next += 1;
        }
        Ok(IfcIndexProgress { processed: self.next, total, complete: self.next == total })
    }
}

/// 🧵 Resumable serialization of a projected IFC4 catalogue. Each checkpoint emits one Part 21 record.
#[derive(semio_framework_value::RetireOwned)]
pub struct IfcStepWriter {
    document: Part21Document,
    next: usize,
}

impl IfcStepWriter {
    /// 🏗️ Projects the catalogue before serialization begins.
    pub fn new(catalogue: &Catalogue) -> Result<Self, IfcLibraryError> {
        Ok(Self { document: project_ifc(catalogue)?, next: 0 })
    }

    /// ⏭️ Emits the next record, or returns `None` after the footer.
    pub fn next_record(&mut self) -> Option<String> {
        let count = self.document.instances.len();
        let result = if self.next == 0 {
            write_part21_header(&self.document.header)
        } else if self.next <= count {
            write_part21_instance(&self.document.instances[self.next - 1])
        } else if self.next == count + 1 {
            write_part21_footer().to_owned()
        } else {
            return None;
        };
        self.next += 1;
        Some(result)
    }
}

/// 📤 Exports the catalogue project and manufacturer alongside a scoped IFC4 type library.
pub fn export_ifc_step(catalogue: &Catalogue) -> Result<String, IfcLibraryError> {
    let mut job = IfcExportJob::new(catalogue, usize::MAX);
    job.advance(usize::MAX)?;
    Ok(job.take_output().expect("complete export").concat())
}

/// 📍 Stage of a retained IFC catalogue projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(semio_framework_value::RetireOwned)]
pub enum IfcProjectionPhase { Index, Context, Documents, Classes, Products, Memberships, Declaration, Complete, Failed }

/// 📊 Completed projection work units and the current phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IfcProjectionProgress {
    pub phase: IfcProjectionPhase,
    pub processed: usize,
    pub total: usize,
}

/// 🏗️ Retained catalogue projection; each advance consumes a caller-supplied work budget.
#[derive(semio_framework_value::RetireOwned)]
pub struct IfcProjection<S: IfcCatalogueSource> {
    index: IfcCatalogueIndex<S>,
    phase: IfcProjectionPhase,
    processed: usize,
    total: usize,
    builder: Option<Part21Builder>,
    properties: Option<properties::CatalogueProperties>,
    pending_product: Option<(usize, usize, properties::ProductPropertyCursor)>,
    retired_properties: Vec<properties::ProductPropertyCursor>,
    pending_membership: Option<(String, u64, ReferenceCursor)>,
    pending_declaration: Option<ReferenceCursor>,
    retired_references: Vec<ReferenceCursor>,
    library: u64,
    definitions: Vec<u64>,
    groups: BTreeMap<String, (u64, Vec<u64>)>,
    document: Option<Part21Document>,
}

impl<S: IfcCatalogueSource> IfcProjection<S> {
    /// 🌱 Creates an empty projection without traversing the catalogue.
    pub fn new(source: S) -> Self {
        let catalogue = source.catalogue();
        let total = catalogue.product_classes.len() * 3 + catalogue.product_series.len() + catalogue.property_definitions.len() + catalogue.products.len() * 2 + catalogue.descriptive_objects.len() * 2 + 2;
        Self { index: IfcCatalogueIndex::new(source), phase: IfcProjectionPhase::Index, processed: 0, total, builder: Some(Part21Builder::new()), properties: None, pending_product: None, retired_properties: Vec::new(), pending_membership: None, pending_declaration: None, retired_references: Vec::new(), library: 0, definitions: Vec::new(), groups: BTreeMap::new(), document: None }
    }

    /// ⏭️ Advances by at most `budget` work units and reports progress.
    pub fn advance(&mut self, budget: usize) -> Result<IfcProjectionProgress, IfcLibraryError> {
        if self.phase == IfcProjectionPhase::Failed { return Err(IfcLibraryError::IndexStopped); }
        let result = self.advance_inner(budget);
        if result.is_err() { self.phase = IfcProjectionPhase::Failed; }
        result
    }

    fn advance_inner(&mut self, mut budget: usize) -> Result<IfcProjectionProgress, IfcLibraryError> {
        while budget > 0 {
            match self.phase {
                IfcProjectionPhase::Index => {
                    let before = self.index.next;
                    let progress = self.index.advance(budget)?;
                    let used = progress.processed - before;
                    self.processed += used;
                    budget -= used;
                    if progress.complete { self.phase = IfcProjectionPhase::Context; } else { break; }
                }
                IfcProjectionPhase::Context => {
                    let catalogue = self.index.source.catalogue();
    let catalogue_id = &catalogue.id.0;
    input_limit(catalogue_id, "catalogue ID", IFC_IDENTIFIER_BYTES)?;
    input_limit(&catalogue.manufacturer.id, "manufacturer ID", IFC_IDENTIFIER_BYTES)?;
    input_limit(&catalogue.manufacturer.names.preferred.text, "manufacturer name", IFC_IDENTIFIER_BYTES)?;
    input_limit(&catalogue.dictionary.id, "dictionary ID", IFC_IDENTIFIER_BYTES)?;
    input_limit(&catalogue.dictionary.version, "dictionary version", IFC_IDENTIFIER_BYTES)?;
    let root_id = |role, id| global_id(catalogue_id, role, id);
    let builder = self.builder.as_mut().expect("projection builder");
    let catalogue_name = label(&catalogue.metadata.names.preferred.text)?;
    let project = builder.alloc("IFCPROJECT", vec![
        root_id("project", ""), V::Unset, catalogue_name.clone(),
        V::Str(catalogue_id.clone()), V::Unset, V::Unset, V::Unset, V::Unset, V::Unset,
    ]);
    let library = builder.alloc("IFCPROJECTLIBRARY", vec![
        root_id("library", ""), V::Unset, catalogue_name,
        V::Str(catalogue_id.clone()), V::Unset, V::Unset, V::Unset, V::Unset, V::Unset,
    ]);
    let manufacturer = &catalogue.manufacturer;
    let manufacturer_id = label(&manufacturer.id).map_err(|_| IfcLibraryError::ManufacturerId(manufacturer.id.clone()))?;
    let preferred_name = &manufacturer.names.preferred.text;
    let manufacturer_name = label(preferred_name).map_err(|_| IfcLibraryError::ManufacturerName(preferred_name.clone()))?;
    let role = builder.alloc("IFCACTORROLE", vec![
        V::Enum("MANUFACTURER".into()), V::Unset, V::Unset,
    ]);
    let organisation = builder.alloc("IFCORGANIZATION", vec![
        manufacturer_id, manufacturer_name, V::Unset, refs([role]), V::Unset,
    ]);
    let actor = builder.alloc("IFCACTOR", vec![
        root_id("manufacturer", &manufacturer.id), V::Unset, V::Unset, V::Unset,
        V::Unset, V::Ref(organisation),
    ]);
    builder.alloc("IFCRELDECLARES", vec![
        root_id("project-declaration", ""), V::Unset, V::Unset, V::Unset,
        V::Ref(project), refs([library, actor]),
    ]);
    let dictionary = if !catalogue.dictionary.id.trim().is_empty() {
        let version = if catalogue.dictionary.version.trim().is_empty() {
            V::Unset
        } else {
            label(&catalogue.dictionary.version)?
        };
        let dictionary = builder.alloc("IFCLIBRARYINFORMATION", vec![
            label(&catalogue.dictionary.id)?, version, V::Unset, V::Unset, V::Unset, V::Unset,
        ]);
        builder.alloc("IFCRELASSOCIATESLIBRARY", vec![
            root_id("dictionary", &catalogue.dictionary.id), V::Unset, V::Unset, V::Unset,
            refs([library]), V::Ref(dictionary),
        ]);
        Some(dictionary)
    } else {
        None
    };
                    self.library = library;
                    self.properties = Some(properties::CatalogueProperties::from_index(std::mem::take(&mut self.index.definitions), dictionary));
                    self.phase = IfcProjectionPhase::Documents;
                    self.processed += 1;
                    budget -= 1;
                }
                IfcProjectionPhase::Documents => {
                    let Some((id, index)) = self.index.documents.pop_first() else { self.phase = IfcProjectionPhase::Classes; continue };
                    let catalogue = self.index.source.catalogue();
                    let row = &catalogue.descriptive_objects[index];
                    let builder = self.builder.as_mut().expect("projection builder");
                    let info = builder.alloc("IFCDOCUMENTINFORMATION", vec![
                        label(&id)?, label(&id)?, V::Unset, V::Unset, V::Unset, V::Unset, V::Unset, V::Unset, V::Unset, V::Unset, V::Unset, V::Unset, label(&row.media_type)?, V::Unset, V::Unset, V::Unset, V::Unset,
                    ]);
                    let reference = builder.alloc("IFCDOCUMENTREFERENCE", vec![V::Str(row.uri.clone()), label(&id)?, V::Unset, V::Unset, V::Ref(info)]);
                    builder.alloc("IFCRELASSOCIATESDOCUMENT", vec![global_id(&catalogue.id.0, "document", &id), V::Unset, V::Unset, V::Unset, refs([self.library]), V::Ref(reference)]);
                    self.processed += 1;
                    budget -= 1;
                }
                IfcProjectionPhase::Classes => {
                    let Some((id, class_index)) = self.index.classes.pop_first() else { self.phase = IfcProjectionPhase::Products; continue };
                    let catalogue = self.index.source.catalogue();
                    let class = &catalogue.product_classes[class_index];
                    let group = self.builder.as_mut().expect("projection builder").alloc("IFCGROUP", vec![
                        global_id(&catalogue.id.0, "class", &id), V::Unset, label(&class.names.preferred.text)?, V::Str(id.clone()), V::Unset,
                    ]);
                    self.definitions.push(group);
                    self.groups.insert(id, (group, Vec::new()));
                    self.processed += 1;
                    budget -= 1;
                }
                IfcProjectionPhase::Products => {
                    if self.pending_product.is_none() {
                        let Some((_, product_index)) = self.index.products.pop_first() else { self.phase = IfcProjectionPhase::Memberships; continue };
                        let catalogue = self.index.source.catalogue();
                        let product = &catalogue.products[product_index];
                        let series_index = self.index.series[product.series_id.as_str()];
                        self.pending_product = Some((product_index, series_index, properties::ProductPropertyCursor::new()));
                    }
                    let catalogue = self.index.source.catalogue();
                    let (product_index, series_index, cursor) = self.pending_product.as_mut().expect("pending product");
                    let product = &catalogue.products[*product_index];
                    let series = &catalogue.product_series[*series_index];
                    let builder = self.builder.as_mut().expect("projection builder");
                    let step = cursor.step(self.properties.as_mut().expect("projection properties"), builder, &catalogue.id.0, &catalogue.property_definitions, series, product)?;
                    match step {
                        properties::PropertyStep::Progress => { self.total += 1; }
                        properties::PropertyStep::Complete(property_set) => {
                            let class = self.groups.get_mut(series.class_id.as_str()).ok_or_else(|| IfcLibraryError::ProductMembership(product.id.clone()))?;
                            let entity = builder.alloc("IFCBUILDINGELEMENTPROXYTYPE", vec![
                                global_id(&catalogue.id.0, "product", &product.id), V::Unset, label(&product.names.preferred.text)?,
                                V::Unset, V::Unset, property_set, V::Unset, label(&product.id)?, V::Unset, V::Enum("NOTDEFINED".into()),
                            ]);
                            self.definitions.push(entity);
                            class.1.push(entity);
                            let (_, _, retired) = self.pending_product.take().expect("pending product");
                            self.retired_properties.push(retired);
                        }
                    }
                    self.processed += 1;
                    budget -= 1;
                }
                IfcProjectionPhase::Memberships => {
                    if self.pending_membership.is_none() {
                        let Some((id, (group, members))) = self.groups.pop_first() else { self.phase = IfcProjectionPhase::Declaration; continue };
                        self.pending_membership = Some((id, group, ReferenceCursor::new(members)));
                    }
                    let (id, group, cursor) = self.pending_membership.as_mut().expect("pending membership");
                    if cursor.step() {
                        self.total += 1;
                    } else {
                        if !cursor.ids.is_empty() {
                            self.builder.as_mut().expect("projection builder").alloc("IFCRELASSIGNSTOGROUP", vec![
                                global_id(&self.index.source.catalogue().id.0, "membership", id), V::Unset, V::Unset, V::Unset, cursor.take_value(), V::Unset, V::Ref(*group),
                            ]);
                        }
                        let (_, _, retired) = self.pending_membership.take().expect("pending membership");
                        self.retired_references.push(retired);
                    }
                    self.processed += 1;
                    budget -= 1;
                }
                IfcProjectionPhase::Declaration => {
                    if self.pending_declaration.is_none() {
                        self.pending_declaration = Some(ReferenceCursor::new(std::mem::take(&mut self.definitions)));
                    }
                    let cursor = self.pending_declaration.as_mut().expect("pending declaration");
                    if cursor.step() {
                        self.total += 1;
                        self.processed += 1;
                        budget -= 1;
                        continue;
                    }
                    let mut builder = self.builder.take().expect("projection builder");
                    if !cursor.ids.is_empty() {
                        builder.alloc("IFCRELDECLARES", vec![
                            global_id(&self.index.source.catalogue().id.0, "declaration", ""), V::Unset, V::Unset, V::Unset, V::Ref(self.library), cursor.take_value(),
                        ]);
                    }
                    self.retired_references.push(self.pending_declaration.take().expect("pending declaration"));
    let mut header = Part21Header::iso_10303_21_minimum();
    header.file_description = vec![V::List(vec![V::Str("IFC4 catalogue type library".into())]), V::Str("2;1".into())];
    header.file_name[0] = V::Str("catalogue.ifc".into());
    header.file_name[1] = V::Str("1970-01-01T00:00:00".into());
    header.file_name[5] = V::Str("semio ISO 16757 catalogue".into());
    header.file_schema = vec![V::List(vec![V::Str("IFC4".into())])];
                    self.document = Some(builder.build(header));
                    self.phase = IfcProjectionPhase::Complete;
                    self.processed += 1;
                    budget -= 1;
                }
                IfcProjectionPhase::Complete => break,
                IfcProjectionPhase::Failed => return Err(IfcLibraryError::IndexStopped),
            }
        }
        Ok(IfcProjectionProgress { phase: self.phase, processed: self.processed, total: self.total })
    }

    /// 🧵 Takes the finished document as a record writer; incomplete projections yield nothing.
    pub fn take_writer(&mut self) -> Option<IfcStepWriter> {
        self.document.take().map(|document| IfcStepWriter { document, next: 0 })
    }
}

/// 📄 A completed IFC output read in bounded byte slices without joining its records.
pub struct IfcOutputCursor {
    records: Vec<String>,
    record: usize,
    offset: usize,
}

impl IfcOutputCursor {
    /// 📦 Returns the original records only before the cursor has advanced.
    pub fn into_records(self) -> Result<Vec<String>, Self> {
        if self.is_at_start() { Ok(self.records) } else { Err(self) }
    }

    /// 🌱 Reports whether no output byte has been read.
    pub fn is_at_start(&self) -> bool { self.record == 0 && self.offset == 0 }

    /// 📏 Reports whether every output byte has been read.
    pub fn is_complete(&self) -> bool { self.record == self.records.len() }

    /// 👁️ Borrows the next bytes without advancing the cursor.
    pub fn peek(&self, maximum: usize) -> Option<&[u8]> {
        if maximum == 0 || self.is_complete() { return None; }
        let bytes = self.records[self.record].as_bytes();
        Some(&bytes[self.offset..self.offset + maximum.min(bytes.len() - self.offset)])
    }

    /// 📍 Advances within the current record after a caller has accepted its bytes.
    pub fn consume(&mut self, count: usize) -> bool {
        if self.is_complete() || count == 0 || count > self.records[self.record].len() - self.offset { return false; }
        self.offset += count;
        if self.offset == self.records[self.record].len() { self.record += 1; self.offset = 0; }
        true
    }

    /// ⏭️ Returns at most `maximum` consecutive bytes from one nonempty record.
    pub fn next(&mut self, maximum: usize) -> Option<&[u8]> {
        if maximum == 0 || self.is_complete() { return None; }
        let bytes = self.records[self.record].as_bytes();
        let start = self.offset;
        let end = start + maximum.min(bytes.len() - start);
        self.offset = end;
        let index = self.record;
        if end == bytes.len() { self.record += 1; self.offset = 0; }
        Some(&self.records[index].as_bytes()[start..end])
    }
}

/// 📬 One allocation-free serializer step and its optional emitted byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IfcByteProgress { pub byte: Option<u8>, pub complete: bool }

/// 📍 Current phase of the retained IFC export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(semio_framework_value::RetireOwned)]
pub enum IfcExportPhase { Projection(IfcProjectionPhase), Serialization, Complete, Cancelled, Failed }

/// 📊 Completed work units and serialization output accumulated so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IfcExportProgress {
    pub phase: IfcExportPhase,
    pub processed: usize,
    pub projection_total: usize,
    pub records: usize,
    pub bytes: usize,
}

/// 📦 Retained projection and serialization; only a complete output can be taken.
#[derive(semio_framework_value::RetireOwned)]
pub struct IfcExportJob<S: IfcCatalogueSource> {
    projection: Option<IfcProjection<S>>,
    writer: Option<stream::IfcByteWriter>,
    pending_output: String,
    phase: IfcExportPhase,
    processed: usize,
    projection_total: usize,
    records: usize,
    bytes: usize,
    byte_limit: usize,
    streaming: bool,
    output: Option<Vec<String>>,
}

impl<S: IfcCatalogueSource> IfcExportJob<S> {
    /// 🌱 Creates an export without traversing the source.
    pub fn new(source: S, byte_limit: usize) -> Self {
        let projection = IfcProjection::new(source);
        let projection_total = projection.total;
        Self { projection: Some(projection), writer: None, pending_output: String::new(), phase: IfcExportPhase::Projection(IfcProjectionPhase::Index), processed: 0, projection_total, records: 0, bytes: 0, byte_limit, streaming: false, output: Some(Vec::new()) }
    }

    /// ⏭️ Advances by at most `budget` projection items or serialized records.
    pub fn advance(&mut self, mut budget: usize) -> Result<IfcExportProgress, IfcLibraryError> {
        if self.phase == IfcExportPhase::Failed { return Err(IfcLibraryError::IndexStopped); }
        if self.streaming { return Err(IfcLibraryError::StreamingState); }
        if let (IfcExportPhase::Projection(_), Some(projection)) = (self.phase, &mut self.projection) {
            let before = projection.processed;
            let progress = match projection.advance(budget) {
                Ok(progress) => progress,
                Err(error) => { self.phase = IfcExportPhase::Failed; return Err(error); }
            };
            let used = progress.processed - before;
            self.processed += used;
            self.projection_total = progress.total;
            budget -= used;
            self.phase = IfcExportPhase::Projection(progress.phase);
            if progress.phase == IfcProjectionPhase::Complete {
                self.writer = projection.take_writer().map(|writer| stream::IfcByteWriter::new(writer.document));
                self.phase = IfcExportPhase::Serialization;
            }
        }
        while budget > 0 && self.phase == IfcExportPhase::Serialization {
            let writer = self.writer.as_mut().expect("export writer");
            if let Some(byte) = writer.step() {
                let Some(bytes) = self.bytes.checked_add(1).filter(|bytes| *bytes <= self.byte_limit) else {
                    self.phase = IfcExportPhase::Failed;
                    return Err(IfcLibraryError::OutputLimit(self.byte_limit.to_string()));
                };
                assert!(byte.is_ascii(), "IFC projection serializes ASCII Part 21 bytes");
                self.pending_output.push(char::from(byte));
                self.bytes = bytes;
            }
            self.records = writer.records();
            self.processed += 1;
            budget -= 1;
            if self.pending_output.len() == 4096 || writer.complete() && !self.pending_output.is_empty() {
                self.output.as_mut().expect("export output").push(std::mem::take(&mut self.pending_output));
            }
            if writer.complete() { self.phase = IfcExportPhase::Complete; }
        }
        Ok(IfcExportProgress { phase: self.phase, processed: self.processed, projection_total: self.projection_total, records: self.records, bytes: self.bytes })
    }

    /// 🌊 Selects direct byte streaming before any serialization output is buffered.
    pub fn begin_streaming(&mut self) -> Result<(), IfcLibraryError> {
        if self.streaming || self.phase != IfcExportPhase::Serialization || self.bytes != 0 { return Err(IfcLibraryError::StreamingState); }
        self.streaming = true;
        Ok(())
    }

    /// 📍 Reports whether the direct stream has been selected.
    pub fn is_streaming(&self) -> bool { self.streaming }

    /// ⏭️ Performs one allocation-free serializer work unit without publishing its byte.
    pub fn stream_step(&mut self) -> Result<IfcByteProgress, IfcLibraryError> {
        if !self.streaming || self.phase != IfcExportPhase::Serialization { return Err(IfcLibraryError::StreamingState); }
        let writer = self.writer.as_mut().expect("export writer");
        let byte = writer.step();
        if let Some(byte) = byte {
            if !byte.is_ascii() { self.phase = IfcExportPhase::Failed; return Err(IfcLibraryError::StreamingState); }
            let Some(bytes) = self.bytes.checked_add(1).filter(|bytes| *bytes <= self.byte_limit) else {
                self.phase = IfcExportPhase::Failed;
                return Err(IfcLibraryError::StreamingOutputLimit);
            };
            self.bytes = bytes;
        }
        self.records = writer.records();
        self.processed += 1;
        let complete = writer.complete();
        if complete { self.phase = IfcExportPhase::Complete; }
        Ok(IfcByteProgress { byte, complete })
    }

    /// 🛑 Cancels the export and prevents publication of partial output.
    pub fn cancel(&mut self) {
        if self.phase != IfcExportPhase::Complete {
            self.phase = IfcExportPhase::Cancelled;
        }
    }

    /// 🔎 Borrows the retained source for host authority verification.
    pub fn source(&self) -> Option<&S> {
        self.projection.as_ref().map(|projection| &projection.index.source)
    }

    /// 🧹 Gives terminal lifecycle code access to the retained source for controlled retirement.
    pub fn terminal_source_mut(&mut self) -> Option<&mut S> {
        match self.phase {
            IfcExportPhase::Complete | IfcExportPhase::Cancelled | IfcExportPhase::Failed => self.projection.as_mut().map(|projection| &mut projection.index.source),
            _ => None,
        }
    }

    /// 📄 Takes complete output as a byte cursor suitable for funded host pages.
    pub fn take_output_cursor(&mut self) -> Option<IfcOutputCursor> {
        self.take_output().map(|records| IfcOutputCursor { records, record: 0, offset: 0 })
    }

    /// 📥 Takes the complete records once; unfinished or unsuccessful exports yield nothing.
    pub fn take_output(&mut self) -> Option<Vec<String>> {
        if self.phase == IfcExportPhase::Complete && !self.streaming { self.output.take() } else { None }
    }
}

fn project_ifc(catalogue: &Catalogue) -> Result<Part21Document, IfcLibraryError> {
    let mut projection = IfcProjection::new(catalogue);
    projection.advance(usize::MAX)?;
    Ok(projection.take_writer().expect("complete projection").document)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkpoints_match_canonical_part21_writer() {
        let catalogue = semio_s_artifact_norm_iso16757_model::Iso16757Snapshot::default().catalogue;
        let expected = semio_s_artifact_stdio_contract_part21::write_part21(&project_ifc(&catalogue).unwrap());
        let mut writer = IfcStepWriter::new(&catalogue).unwrap();
        let mut actual = String::new();
        while let Some(record) = writer.next_record() {
            actual.push_str(&record);
        }
        assert_eq!(actual, expected);
        assert!(writer.next_record().is_none());
    }

    #[test]
    fn dimensional_catalogue_matches_native_writer_and_stream() {
        let mut catalogue = semio_s_artifact_norm_iso16757_model::Iso16757Snapshot::reference_fixture().catalogue;
        let value = catalogue.products[0].variants[0].property_values[0].clone();
        let mut area_definition = catalogue.property_definitions[0].clone();
        area_definition.id = "area".into();
        let area_unit = area_definition.unit.as_mut().unwrap();
        area_unit.dimension = semio_s_artifact_norm_iso16757_model::DimensionSignature::LENGTH_2;
        area_unit.si_factor = 0.000001;
        let mut volume_definition = area_definition.clone();
        volume_definition.id = "volume".into();
        let volume_unit = volume_definition.unit.as_mut().unwrap();
        volume_unit.dimension = semio_s_artifact_norm_iso16757_model::DimensionSignature::LENGTH_3;
        volume_unit.si_factor = 0.001;
        let mut mass_definition = volume_definition.clone();
        mass_definition.id = "mass".into();
        let mass_unit = mass_definition.unit.as_mut().unwrap();
        mass_unit.dimension = semio_s_artifact_norm_iso16757_model::DimensionSignature::MASS;
        mass_unit.si_factor = 0.001;
        let mut duration_definition = mass_definition.clone();
        duration_definition.id = "duration".into();
        let duration_unit = duration_definition.unit.as_mut().unwrap();
        duration_unit.dimension = semio_s_artifact_norm_iso16757_model::DimensionSignature::TIME;
        duration_unit.si_factor = 60.0;
        let mut temperature_definition = duration_definition.clone();
        temperature_definition.id = "temperature".into();
        let temperature_unit = temperature_definition.unit.as_mut().unwrap();
        temperature_unit.symbol = "°C".into();
        temperature_unit.dimension = semio_s_artifact_norm_iso16757_model::DimensionSignature::TEMPERATURE;
        temperature_unit.si_factor = 1.0;
        let mut pressure_definition = temperature_definition.clone();
        pressure_definition.id = "pressure".into();
        pressure_definition.unit.as_mut().unwrap().dimension = semio_s_artifact_norm_iso16757_model::DimensionSignature::PRESSURE;
        catalogue.property_definitions.extend([area_definition, volume_definition, mass_definition, duration_definition, temperature_definition, pressure_definition]);
        let mut area = value.clone(); area.definition_id = "area".into(); area.value = semio_s_artifact_norm_iso16757_model::CatalogueValue::Decimal { value: 2500000.0 };
        let mut volume = value.clone(); volume.definition_id = "volume".into(); volume.value = semio_s_artifact_norm_iso16757_model::CatalogueValue::Decimal { value: 125.0 };
        let mut mass = value.clone(); mass.definition_id = "mass".into(); mass.value = semio_s_artifact_norm_iso16757_model::CatalogueValue::Decimal { value: 2500.0 };
        let mut duration = value.clone(); duration.definition_id = "duration".into(); duration.value = semio_s_artifact_norm_iso16757_model::CatalogueValue::Decimal { value: 2.0 };
        let mut temperature = value.clone(); temperature.definition_id = "temperature".into(); temperature.value = semio_s_artifact_norm_iso16757_model::CatalogueValue::Decimal { value: -40.0 };
        let mut pressure = temperature.clone(); pressure.definition_id = "pressure".into();
        catalogue.products[0].static_properties = vec![value, area, volume, mass, duration, temperature, pressure];
        assert!(matches!(export_ifc_step(&catalogue), Err(IfcLibraryError::PropertyValue(id)) if id == "pressure"));
        catalogue.products[0].static_properties.pop();
        let expected = semio_s_artifact_stdio_contract_part21::write_part21(&project_ifc(&catalogue).unwrap());
        assert!(expected.contains("IFCLENGTHMEASURE(0.05)"));
        assert!(expected.contains("IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)"));
        assert!(expected.contains("IFCAREAMEASURE(2.5)"));
        assert!(expected.contains("IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.)"));
        assert!(expected.contains("IFCVOLUMEMEASURE(0.125)"));
        assert!(expected.contains("IFCSIUNIT(*,.VOLUMEUNIT.,$,.CUBIC_METRE.)"));
        assert!(expected.contains("IFCMASSMEASURE(2.5)"));
        assert!(expected.contains("IFCSIUNIT(*,.MASSUNIT.,.KILO.,.GRAM.)"));
        assert!(expected.contains("IFCTIMEMEASURE(120."));
        assert!(expected.contains("IFCSIUNIT(*,.TIMEUNIT.,$,.SECOND.)"));
        assert!(expected.contains("IFCTHERMODYNAMICTEMPERATUREMEASURE(-40."));
        assert!(expected.contains("IFCSIUNIT(*,.THERMODYNAMICTEMPERATUREUNIT.,$,.DEGREE_CELSIUS.)"));
        assert_eq!(export_ifc_step(&catalogue).unwrap(), expected);
        let mut job = IfcExportJob::new(&catalogue, usize::MAX);
        while !matches!(job.advance(1).unwrap().phase, IfcExportPhase::Serialization) {}
        job.begin_streaming().unwrap();
        let mut actual = Vec::new();
        loop {
            let progress = job.stream_step().unwrap();
            if let Some(byte) = progress.byte { actual.push(byte); }
            if progress.complete { break; }
        }
        assert_eq!(actual, expected.as_bytes());
        assert!(job.take_output().is_none());
    }


    #[test]
    fn catalogue_documents_preserve_scoped_fields() {
        use semio_s_artifact_norm_iso16757_model::part_1::DescriptiveObject;
        let cases: serde_json::Value = serde_json::from_str(include_str!("documents.json")).unwrap();
        let mut catalogue = semio_s_artifact_norm_iso16757_model::Iso16757Snapshot::reference_fixture().catalogue;
        catalogue.descriptive_objects.clear();
        for row in cases.as_array().unwrap() {
            let object = DescriptiveObject { id: row["id"].as_str().unwrap().into(), uri: row["uri"].as_str().unwrap().into(), media_type: row["mediaType"].as_str().unwrap().into(), language: row["language"].as_str().map(str::to_owned), checksum: row["checksum"].as_str().map(str::to_owned) };
            catalogue.descriptive_objects = vec![object.clone()];
            let result = export_ifc_step(&catalogue);
            if row["outcome"] == "refuse" { assert!(result.is_err()); continue; }
            let text = result.unwrap();
            assert!(text.contains("IFCDOCUMENTINFORMATION("));
            assert!(text.contains("IFCDOCUMENTREFERENCE("));
            assert!(text.contains("IFCRELASSOCIATESDOCUMENT("));
            assert!(text.contains(&object.media_type));
            assert!(text.contains(&object.uri));
            catalogue.descriptive_objects.push(object);
            assert!(export_ifc_step(&catalogue).is_err());
        }
        catalogue.descriptive_objects = cases.as_array().unwrap().iter().filter(|row| row["outcome"] == "project").map(|row| DescriptiveObject { id: row["id"].as_str().unwrap().into(), uri: row["uri"].as_str().unwrap().into(), media_type: row["mediaType"].as_str().unwrap().into(), language: None, checksum: None }).collect();
        let first = export_ifc_step(&catalogue).unwrap();
        catalogue.descriptive_objects.reverse();
        assert_eq!(first, export_ifc_step(&catalogue).unwrap());
        let mut job = IfcExportJob::new(&catalogue, usize::MAX);
        while !matches!(job.advance(1).unwrap().phase, IfcExportPhase::Serialization) {}
        job.begin_streaming().unwrap();
        let mut bytes = Vec::new();
        loop { let step = job.stream_step().unwrap(); if let Some(byte) = step.byte { bytes.push(byte); } if step.complete { break; } }
        assert_eq!(bytes, first.as_bytes());
        let mut cancelled = IfcExportJob::new(&catalogue, usize::MAX);
        cancelled.advance(1).unwrap();
        cancelled.cancel();
        assert!(cancelled.take_output().is_none());
        catalogue.descriptive_objects[0].uri = "x".repeat(IFC_TEXT_BYTES + 1);
        assert!(export_ifc_step(&catalogue).is_err());
    }

}
