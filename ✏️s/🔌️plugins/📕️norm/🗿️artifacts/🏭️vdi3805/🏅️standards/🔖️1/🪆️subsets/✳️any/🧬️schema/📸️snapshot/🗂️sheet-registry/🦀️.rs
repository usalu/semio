//! 🗂️ Sheet registry of the VDI 3805 snapshot: the sheet and edition identifiers with their DSL field bindings, the schema status, the domain and the sheet entry table. See [`super`].

/// 📄️ Sheet identifier (1…100).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(transparent)]
pub struct SheetId(pub u16);

impl SheetId {
    pub fn part_str(self) -> String {
        format!("{}", self.0)
    }
}

/// 🔗️ Hand `DslField` bridge for `SheetId`: a tuple ("newtype") struct has no named fields for
/// `#[derive(dsl::DslRecord)]` to enumerate, so it binds directly as `Shape::UInt` instead of
/// changing its public tuple shape (used pervasively as `.0` across this crate).
impl semio_framework_dsl_record::BorrowedDslField for SheetId{const SHAPE:semio_framework_dsl_record::BorrowedShape=semio_framework_dsl_record::BorrowedShape::UInt;}

impl semio_framework_dsl_record::DslField for SheetId {
    fn shape_controlled<C:semio_framework_dsl_record::NativeSchemaControl>(control:&mut C)->Result<semio_framework_dsl_record::Shape,semio_framework_value::ValueError>{<u16 as semio_framework_dsl_record::DslField>::shape_controlled(control)}
    fn to_value_controlled(&self,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<semio_framework_dsl_record::FieldValue,semio_framework_value::ValueError>{<u16 as semio_framework_dsl_record::DslField>::to_value_controlled(&self.0,control)}

    fn from_value_controlled(value: &semio_framework_dsl_record::FieldValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self,semio_framework_value::ValueError> {
        <u16 as semio_framework_dsl_record::DslField>::from_value_controlled(value, control).map(Self)
    }
    fn shape() -> semio_framework_dsl_record::Shape {
        semio_framework_dsl_record::Shape::UInt
    }
    fn to_value(&self) -> semio_framework_dsl_record::FieldValue {
        semio_framework_dsl_record::FieldValue::UInt(self.0 as u64)
    }
    fn from_value(value: &semio_framework_dsl_record::FieldValue) -> Result<Self, String> {
        match value {
            semio_framework_dsl_record::FieldValue::UInt(v) => u16::try_from(*v).map(Self).map_err(|_| format!("sheet id {v} out of range for u16")),
            other => Err(format!("expected UInt, found {other:?}")),
        }
    }
}

/// 📅️ Edition identifier (year + month).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct EditionId {
    pub year: u16,
    pub month: u8,
}

impl EditionId {
    pub const fn new(year: u16, month: u8) -> Self {
        Self { year, month }
    }

    pub fn key(self) -> u32 {
        (self.year as u32) * 100 + self.month as u32
    }
}

/// 📊️ Schema lifecycle status.
#[derive(Clone, Copy, Debug, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum SchemaStatus {
    Published,
    Checked,
    Draft,
    Project,
    Withdrawn,
    Superseded,
    HistoricalProposal,
    Reserved,
}

impl SchemaStatus {
    pub fn is_operative(self) -> bool {
        matches!(self, Self::Published | Self::Checked)
    }
}

/// 🏷️ Building-services domain filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum Domain {
    Heating,
    Ventilation,
    Sanitary,
    BuildingAutomation,
    Electrical,
    Generic,
}

/// 📋️ Sheet registry entry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetEntry {
    pub id: SheetId,
    pub title_de: &'static str,
    pub title_en: &'static str,
    pub status: SchemaStatus,
    pub domains: &'static [Domain],
    pub part1_edition: Option<EditionId>,
    pub current_edition: Option<EditionId>,
}

/// 📋️ The announced revision project has no published edition.
pub const PART_18_PROJECT: SheetEntry = SheetEntry { id: SheetId(18), title_de: "Flächenheizung und -kühlung", title_en: "Panel heating and cooling", status: SchemaStatus::Project, domains: &[Domain::Heating], part1_edition: None, current_edition: None };

/// 📝️ The 2022 draft expands Part 37 beyond its operative 2011 edition.
pub const PART_37_DRAFT: SheetEntry = SheetEntry { id: SheetId(37), title_de: "Indirekt beheizte und gekühlte Lufterhitzer/Fan-Coils und dezentrale Fassadenlüftungsgeräte", title_en: "Indirectly heated and cooled air heaters/fan coils and decentralized façade ventilation units", status: SchemaStatus::Draft, domains: &[Domain::Ventilation], part1_edition: None, current_edition: Some(EditionId::new(2022, 11)) };

/// 📚️ The registry of VDI 3805 product-sheet identifiers used by the catalogue.
pub const SHEET_ENTRIES: &[SheetEntry] = &[
    SheetEntry { id: SheetId(1), title_de: "Grundlagen", title_en: "Fundamentals", status: SchemaStatus::Published, domains: &[Domain::Generic], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2022, 7)) },
    SheetEntry { id: SheetId(2), title_de: "Armaturen für Heizungen", title_en: "Heating valve assemblies", status: SchemaStatus::Published, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2021, 12)) },
    SheetEntry { id: SheetId(3), title_de: "Wärmeerzeuger", title_en: "Heat generators", status: SchemaStatus::Published, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2023, 3)) },
    SheetEntry { id: SheetId(4), title_de: "Kreiselpumpen", title_en: "Centrifugal pumps", status: SchemaStatus::Checked, domains: &[Domain::Heating, Domain::Sanitary], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2021, 2)) },
    SheetEntry { id: SheetId(5), title_de: "Luftdurchlässe", title_en: "Air terminals", status: SchemaStatus::Published, domains: &[Domain::Ventilation], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2020, 3)) },
    SheetEntry { id: SheetId(6), title_de: "Heizkörper und Konvektoren", title_en: "Radiators and convectors", status: SchemaStatus::Published, domains: &[Domain::Heating, Domain::Ventilation], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2022, 1)) },
    SheetEntry { id: SheetId(7), title_de: "Ventilatoren", title_en: "Fans", status: SchemaStatus::Published, domains: &[Domain::Ventilation], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2020, 6)) },
    SheetEntry { id: SheetId(8), title_de: "Brenner", title_en: "Burners", status: SchemaStatus::Checked, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2001, 11)), current_edition: Some(EditionId::new(2004, 6)) },
    SheetEntry { id: SheetId(9), title_de: "Modulare RLT-Geräte", title_en: "Modular air handling units", status: SchemaStatus::Published, domains: &[Domain::Ventilation], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2022, 12)) },
    SheetEntry { id: SheetId(10), title_de: "Luftfilter", title_en: "Air filters", status: SchemaStatus::Published, domains: &[Domain::Ventilation], part1_edition: Some(EditionId::new(2001, 11)), current_edition: Some(EditionId::new(2003, 7)) },
    SheetEntry { id: SheetId(11), title_de: "Messgeräte Heizung", title_en: "Meters heating", status: SchemaStatus::Published, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2022, 6)) },
    SheetEntry {
        id: SheetId(12),
        title_de: "Historischer Vorschlag A",
        title_en: "Historical proposal A",
        status: SchemaStatus::HistoricalProposal,
        domains: &[Domain::Generic],
        part1_edition: Some(EditionId::new(2022, 6)),
        current_edition: Some(EditionId::new(2018, 6)),
    },
    SheetEntry {
        id: SheetId(13),
        title_de: "Historischer Vorschlag B",
        title_en: "Historical proposal B",
        status: SchemaStatus::HistoricalProposal,
        domains: &[Domain::Generic],
        part1_edition: Some(EditionId::new(2022, 6)),
        current_edition: Some(EditionId::new(2018, 6)),
    },
    SheetEntry { id: SheetId(14), title_de: "Ventile Lüftung", title_en: "Valves ventilation", status: SchemaStatus::Published, domains: &[Domain::Ventilation], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2023, 3)) },
    SheetEntry { id: SheetId(15), title_de: "Blatt 15", title_en: "Sheet 15", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(16), title_de: "Brandschutz- und Entrauchungsklappen", title_en: "Fire and smoke control dampers", status: SchemaStatus::Published, domains: &[Domain::Ventilation], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2020, 11)) },
    SheetEntry { id: SheetId(17), title_de: "Trinkwasserarmaturen und Komponenten für die Trinkwasserbehandlung", title_en: "Drinking water fittings and components for drinking water treatment", status: SchemaStatus::Published, domains: &[Domain::Sanitary], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2025, 2)) },
    SheetEntry { id: SheetId(18), title_de: "Flächenheizung und -kühlung", title_en: "Panel heating and cooling", status: SchemaStatus::Published, domains: &[Domain::Heating], part1_edition: None, current_edition: Some(EditionId::new(2013, 9)) },
    SheetEntry { id: SheetId(19), title_de: "Thermische Solarkollektoren", title_en: "Thermal solar collectors", status: SchemaStatus::Published, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2022, 3)) },
    SheetEntry { id: SheetId(20), title_de: "Speicher und Durchlauferhitzer", title_en: "Storage tanks and instantaneous water heaters", status: SchemaStatus::Published, domains: &[Domain::Heating, Domain::Sanitary], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2017, 2)) },
    SheetEntry { id: SheetId(21), title_de: "Sanitär-Installationselemente", title_en: "Sanitary installation elements", status: SchemaStatus::Published, domains: &[Domain::Sanitary], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2019, 3)) },
    SheetEntry { id: SheetId(22), title_de: "Wärmepumpen", title_en: "Heat pumps", status: SchemaStatus::Checked, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2019, 3)) },
    SheetEntry { id: SheetId(23), title_de: "Wohnungslüftungsgeräte", title_en: "Ventilation devices for flats", status: SchemaStatus::Published, domains: &[Domain::Ventilation], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2019, 3)) },
    SheetEntry { id: SheetId(24), title_de: "Stellantriebe für TGA-Komponenten", title_en: "Actuators used in building services", status: SchemaStatus::Published, domains: &[Domain::BuildingAutomation], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2019, 4)) },
    SheetEntry {
        id: SheetId(25),
        title_de: "Historischer Vorschlag Sanitär",
        title_en: "Historical proposal sanitary",
        status: SchemaStatus::HistoricalProposal,
        domains: &[Domain::Generic],
        part1_edition: Some(EditionId::new(2022, 6)),
        current_edition: Some(EditionId::new(2018, 6)),
    },
    SheetEntry { id: SheetId(26), title_de: "Kraft-Wärme-Kopplung", title_en: "Combined heat and power generation", status: SchemaStatus::Published, domains: &[Domain::Heating, Domain::Electrical], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2018, 10)) },
    SheetEntry { id: SheetId(27), title_de: "Hydraulisch betriebene Deckenstrahlungsheizung und -kühlung", title_en: "Hydraulically operated radiant ceiling heating and cooling", status: SchemaStatus::Published, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2025, 7)) },
    SheetEntry { id: SheetId(28), title_de: "Elektrisch und gasbefeuerte Strahlungsheizungen", title_en: "Electric and gas-fired radiant heaters", status: SchemaStatus::Published, domains: &[Domain::Heating, Domain::Electrical], part1_edition: None, current_edition: Some(EditionId::new(2022, 2)) },
    SheetEntry { id: SheetId(29), title_de: "Rohre, Kanäle und Formstücke", title_en: "Pipes, ducts, and fittings", status: SchemaStatus::Checked, domains: &[Domain::Heating, Domain::Ventilation, Domain::Sanitary], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2020, 7)) },
    SheetEntry { id: SheetId(30), title_de: "Blatt 30", title_en: "Sheet 30", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(31), title_de: "Blatt 31", title_en: "Sheet 31", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(32), title_de: "Verteiler und Sammler", title_en: "Manifolds and collectors", status: SchemaStatus::Published, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2013, 11)) },
    SheetEntry { id: SheetId(33), title_de: "Regelungseinrichtungen und Zubehör", title_en: "Controls and accessories", status: SchemaStatus::Checked, domains: &[Domain::BuildingAutomation], part1_edition: None, current_edition: Some(EditionId::new(2018, 9)) },
    SheetEntry { id: SheetId(34), title_de: "Heizkessel für Holz und holzartige Brennstoffe", title_en: "Boilers for wood and wood-like fuels", status: SchemaStatus::Project, domains: &[Domain::Heating], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(35), title_de: "Klappen, Blenden und Volumenstromregler", title_en: "Dampers, blinds and volume-flow controls", status: SchemaStatus::Checked, domains: &[Domain::Ventilation], part1_edition: Some(EditionId::new(2001, 11)), current_edition: Some(EditionId::new(2008, 1)) },
    SheetEntry { id: SheetId(36), title_de: "Elektro-Durchlauferhitzer", title_en: "Electric instantaneous water heaters", status: SchemaStatus::Draft, domains: &[Domain::Sanitary, Domain::Electrical], part1_edition: None, current_edition: Some(EditionId::new(2026, 1)) },
    SheetEntry { id: SheetId(37), title_de: "Dezentrale Fassadenlüftungsgeräte", title_en: "Decentralized façade ventilation units", status: SchemaStatus::Checked, domains: &[Domain::Ventilation], part1_edition: None, current_edition: Some(EditionId::new(2011, 11)) },
    SheetEntry { id: SheetId(38), title_de: "Abläufe und Rückstauverschlüsse für Gebäude- und Grundstücksentwässerung", title_en: "Drains and backwater valves for building and property drainage", status: SchemaStatus::Published, domains: &[Domain::Sanitary], part1_edition: None, current_edition: Some(EditionId::new(2023, 11)) },
    SheetEntry { id: SheetId(39), title_de: "Blatt 39", title_en: "Sheet 39", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(40), title_de: "Abscheideranlagen für die Entwässerung", title_en: "Drainage separator systems", status: SchemaStatus::Published, domains: &[Domain::Sanitary], part1_edition: None, current_edition: Some(EditionId::new(2022, 12)) },
    SheetEntry { id: SheetId(41), title_de: "Fernwärmestationen", title_en: "District heating stations", status: SchemaStatus::Project, domains: &[Domain::Heating], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(42), title_de: "Abscheide- und Entgasungseinrichtungen", title_en: "Separation and degassing equipment", status: SchemaStatus::Project, domains: &[Domain::Heating], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(43), title_de: "Druckhalteeinrichtungen", title_en: "Pressure-maintaining devices", status: SchemaStatus::Checked, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2019, 4)) },
    SheetEntry { id: SheetId(44), title_de: "Druckerhöhung", title_en: "Pressure boosting", status: SchemaStatus::Published, domains: &[Domain::Sanitary], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2022, 6)) },
    SheetEntry { id: SheetId(45), title_de: "Entgasung", title_en: "Degassing", status: SchemaStatus::Published, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2022, 6)) },
    SheetEntry { id: SheetId(46), title_de: "Blatt 46", title_en: "Sheet 46", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(47), title_de: "Blatt 47", title_en: "Sheet 47", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(48), title_de: "Blatt 48", title_en: "Sheet 48", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(49), title_de: "Blatt 49", title_en: "Sheet 49", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(50), title_de: "Brandschutzklappen", title_en: "Fire dampers", status: SchemaStatus::Published, domains: &[Domain::Ventilation], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2022, 6)) },
    SheetEntry { id: SheetId(51), title_de: "Rohrbegleitheizung", title_en: "Trace heating", status: SchemaStatus::Published, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2022, 6)) },
    SheetEntry { id: SheetId(52), title_de: "Solarthermie", title_en: "Solar thermal", status: SchemaStatus::Published, domains: &[Domain::Heating], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2022, 6)) },
    SheetEntry { id: SheetId(53), title_de: "Schaltschränke", title_en: "Control cabinets", status: SchemaStatus::Published, domains: &[Domain::Electrical], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2024, 8)) },
    SheetEntry { id: SheetId(54), title_de: "Befeuchtung", title_en: "Humidification", status: SchemaStatus::Published, domains: &[Domain::Ventilation], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2022, 6)) },
    SheetEntry { id: SheetId(55), title_de: "Entfeuchtung", title_en: "Dehumidification", status: SchemaStatus::Published, domains: &[Domain::Ventilation], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2022, 6)) },
    SheetEntry { id: SheetId(56), title_de: "Blatt 56", title_en: "Sheet 56", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(57), title_de: "Blatt 57", title_en: "Sheet 57", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(58), title_de: "Blatt 58", title_en: "Sheet 58", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(59), title_de: "Blatt 59", title_en: "Sheet 59", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(60), title_de: "Schalter und Steckdosen", title_en: "Switches and sockets", status: SchemaStatus::Published, domains: &[Domain::Electrical], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2026, 4)) },
    SheetEntry { id: SheetId(61), title_de: "Installationssteckverbinder-Systeme", title_en: "Installation connector systems", status: SchemaStatus::Published, domains: &[Domain::Electrical], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2024, 2)) },
    SheetEntry { id: SheetId(62), title_de: "Elektrische Infrastrukturverkabelung", title_en: "Electrical infrastructure wiring", status: SchemaStatus::Published, domains: &[Domain::Electrical], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2025, 7)) },
    SheetEntry { id: SheetId(63), title_de: "Kabeltrassen, Verlegesysteme und Elektroinstallationskanalsysteme", title_en: "Cable trays, laying systems, and electrical installation trunking systems", status: SchemaStatus::Published, domains: &[Domain::Electrical], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2024, 3)) },
    SheetEntry { id: SheetId(64), title_de: "Schienenverteilersysteme", title_en: "Busbar trunking systems", status: SchemaStatus::Published, domains: &[Domain::Electrical], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2024, 8)) },
    SheetEntry { id: SheetId(65), title_de: "Ladestationen für Elektrofahrzeuge", title_en: "Charging stations for electric vehicles", status: SchemaStatus::Draft, domains: &[Domain::Electrical], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2025, 7)) },
    SheetEntry { id: SheetId(66), title_de: "Elektroinstallationsdosen", title_en: "Electrical installation boxes", status: SchemaStatus::Published, domains: &[Domain::Electrical], part1_edition: Some(EditionId::new(2022, 7)), current_edition: Some(EditionId::new(2026, 4)) },
    SheetEntry { id: SheetId(67), title_de: "Blatt 67", title_en: "Sheet 67", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(68), title_de: "Blatt 68", title_en: "Sheet 68", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(69), title_de: "Blatt 69", title_en: "Sheet 69", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(70), title_de: "Blatt 70", title_en: "Sheet 70", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(71), title_de: "Blatt 71", title_en: "Sheet 71", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(72), title_de: "Blatt 72", title_en: "Sheet 72", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(73), title_de: "Blatt 73", title_en: "Sheet 73", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(74), title_de: "Blatt 74", title_en: "Sheet 74", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(75), title_de: "Blatt 75", title_en: "Sheet 75", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(76), title_de: "Blatt 76", title_en: "Sheet 76", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(77), title_de: "Blatt 77", title_en: "Sheet 77", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(78), title_de: "Blatt 78", title_en: "Sheet 78", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(79), title_de: "Blatt 79", title_en: "Sheet 79", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(80), title_de: "Blatt 80", title_en: "Sheet 80", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(81), title_de: "Blatt 81", title_en: "Sheet 81", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(82), title_de: "Blatt 82", title_en: "Sheet 82", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(83), title_de: "Blatt 83", title_en: "Sheet 83", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(84), title_de: "Blatt 84", title_en: "Sheet 84", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(85), title_de: "Blatt 85", title_en: "Sheet 85", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(86), title_de: "Blatt 86", title_en: "Sheet 86", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(87), title_de: "Blatt 87", title_en: "Sheet 87", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(88), title_de: "Blatt 88", title_en: "Sheet 88", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(89), title_de: "Blatt 89", title_en: "Sheet 89", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(90), title_de: "Blatt 90", title_en: "Sheet 90", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(91), title_de: "Blatt 91", title_en: "Sheet 91", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(92), title_de: "Blatt 92", title_en: "Sheet 92", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(93), title_de: "Blatt 93", title_en: "Sheet 93", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(94), title_de: "Blatt 94", title_en: "Sheet 94", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(95), title_de: "Blatt 95", title_en: "Sheet 95", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(96), title_de: "Blatt 96", title_en: "Sheet 96", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(97), title_de: "Blatt 97", title_en: "Sheet 97", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(98), title_de: "Blatt 98", title_en: "Sheet 98", status: SchemaStatus::Reserved, domains: &[Domain::Generic], part1_edition: None, current_edition: None },
    SheetEntry { id: SheetId(99), title_de: "Erweiterungen", title_en: "Extensions", status: SchemaStatus::Published, domains: &[Domain::Generic], part1_edition: Some(EditionId::new(2022, 6)), current_edition: Some(EditionId::new(2022, 6)) },
    SheetEntry { id: SheetId(100), title_de: "Systeme", title_en: "Systems", status: SchemaStatus::Published, domains: &[Domain::Generic], part1_edition: Some(EditionId::new(2011, 10)), current_edition: Some(EditionId::new(2018, 6)) },
];
