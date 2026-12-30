//! 🏷️ DIN V 18599 FieldSpec lookup — SI display units + en/de labels (longest-prefix + `[]` wildcards).

use semio_s_artifact_norm_din18599_model::{HORIZONTAL_IRRADIANCE_LIMITS_W_M2, OUTDOOR_TEMPERATURE_LIMITS_C};
use semio_s_plugin_norm_app_surface::{lookup_norm_field_meta, ClauseRef, FieldLabel, FieldRange, FieldSpec, NormFieldChoice, UnitId};

const fn choice(value: &'static str, label_en: &'static str, label_de: &'static str) -> NormFieldChoice {
    NormFieldChoice { value, label_en, label_de }
}

const BUILDING_CATEGORY: &[NormFieldChoice] = &[
    choice("Residential", "Residential building", "Wohngebäude"),
    choice("NonResidential", "Non-residential building", "Nichtwohngebäude"),
];
const ATTACHMENT: &[NormFieldChoice] = &[
    choice("Detached", "Detached", "Freistehend"),
    choice("SemiDetached", "Semi-detached", "Doppelhaushälfte"),
    choice("EndTerrace", "End of terrace", "Reihenendhaus"),
    choice("MidTerrace", "Mid-terrace", "Reihenmittelhaus"),
];
const CONSTRUCTION_STATE: &[NormFieldChoice] = &[
    choice("NewBuilding", "New building", "Neubau"),
    choice("ExistingBuilding", "Existing building", "Bestandsgebäude"),
];
const USE_CLASS: &[NormFieldChoice] = &[
    choice("Residential", "Residential · dwelling profile unspecified", "Wohnen · Wohngebäudeprofil offen"),
    choice("Office", "Office", "Büro"),
    choice("School", "School", "Schule"),
    choice("ResidentialUpToTwoDwellings", "Residential · 1 or 2 dwellings", "Wohnen · 1 oder 2 Wohneinheiten"),
    choice("ResidentialMultifamily", "Residential · 3 or more dwellings", "Wohnen · ab 3 Wohneinheiten"),
];
const METHOD: &[NormFieldChoice] = &[
    choice("DetailedMonthly", "Detailed monthly balance", "Detailliertes Monatsbilanzverfahren"),
    choice("Tabular", "Tabular method", "Tabellenverfahren"),
];
const AUTOMATION: &[NormFieldChoice] = &[
    choice("A", "A — high energy performance", "A — hohe Energieeffizienz"),
    choice("B", "B — advanced", "B — weiterentwickelt"),
    choice("C", "C — standard", "C — Standard"),
    choice("D", "D — non energy efficient", "D — nicht energieeffizient"),
];
const ELEMENT_KIND: &[NormFieldChoice] = &[
    choice("Wall", "Wall", "Wand"),
    choice("Roof", "Roof", "Dach"),
    choice("Floor", "Floor", "Boden"),
    choice("Door", "Door", "Tür"),
    choice("Window", "Window", "Fenster"),
    choice("CurtainWall", "Curtain wall", "Vorhangfassade"),
    choice("RoofGlazing", "Roof glazing", "Dachverglasung"),
    choice("RoofDome", "Rooflight dome", "Lichtkuppel"),
    choice("GlazedDoor", "Glazed door", "Fenstertür"),
    choice("GroundSlabPerimeter", "Ground slab within 5 m of the edge", "Bodenplatte bis 5 m zum Außenrand"),
    choice("GroundSlabInterior", "Ground slab beyond 5 m from the edge", "Bodenplatte mehr als 5 m vom Außenrand"),
    choice("RoofWindow", "Roof window", "Dachflächenfenster"),
    choice("RooflightStrip", "Rooflight strip", "Lichtband"),
];
const ADJACENCY: &[NormFieldChoice] = &[
    choice("Outdoor", "Outdoor air", "Außenluft"),
    choice("Ground", "Ground", "Erdreich"),
    choice("Unheated", "Unheated room other than attic", "Unbeheizter Raum außer Dachraum"),
    choice("Heated", "Heated space", "Beheizter Raum"),
    choice("UnheatedAttic", "Unheated attic", "Unbeheizter Dachraum"),
];
/// ⛽ GEG Anlage 4 energy carriers (wire value = subject string; labels localized).
const ENERGY_CARRIER: &[NormFieldChoice] = &[
    choice("natural_gas", "Natural gas", "Erdgas"),
    choice("heating_oil", "Heating oil", "Heizöl"),
    choice("electricity", "Electricity (grid mix)", "Strom (Netzmix)"),
    choice("district_heating", "District heating", "Fernwärme"),
    choice("biomass", "Wood", "Holz"),
    choice("lpg", "Liquid petroleum gas", "Flüssiggas"),
    choice("hard_coal", "Hard coal", "Steinkohle"),
    choice("lignite", "Lignite", "Braunkohle"),
    choice("biogas", "Biogas", "Biogas"),
    choice("bio_oil", "Bio-oil", "Bioöl"),
];
/// 🏷️ DIN V 18599-10 Nutzungsprofile (wire codes used in zone.usageProfile).
const USAGE_PROFILE: &[NormFieldChoice] = &[
    choice("WFH", "Residential (home)", "Wohnen"),
    choice("Office", "Office", "Büro"),
    choice("School", "School", "Schule"),
];
/// 🌀 DIN V 18599-10 named fan schedules and the generic usage estimate.
const FAN_SCHEDULE: &[NormFieldChoice] = &[
    choice("generic", "Generic zone estimate", "Allgemeiner Zonenansatz"),
    choice("individualOffice2018", "Individual office, 13 h/day, 250 days/year", "Einzelbüro, 13 h/Tag, 250 Tage/Jahr"),
    choice("groupOffice2018", "Group office, 13 h/day, 250 days/year", "Gruppenbüro, 13 h/Tag, 250 Tage/Jahr"),
    choice("classroomOrKindergarten2018", "Classroom or kindergarten, 9 h/day, 200 days/year", "Klassenraum oder Kindergarten, 9 h/Tag, 200 Tage/Jahr"),
];
/// 🕰️ Explicit occupancy schedules from DIN V 18599-10.
const OCCUPANCY_PROFILE: &[NormFieldChoice] = &[
    choice("none", "No occupancy profile", "Kein Nutzungszeitprofil"),
    choice("individualOffice2018", "Private office", "Einzelbüro"),
    choice("groupOffice2018", "Shared office", "Gruppenbüro"),
    choice("openPlanOffice2018", "Open-plan office", "Großraumbüro"),
    choice("meetingAndSeminar2018", "Meeting or seminar room", "Sitzungs- oder Seminarraum"),
    choice("serviceCounterHall2018", "Public service counter hall", "Schalterhalle"),
    choice("retail2018", "Retail sales area", "Verkaufsfläche"),
    choice("refrigeratedFoodRetail2018", "Food retail with chilled stock", "Lebensmittelverkauf mit Kühlware"),
    choice("schoolClassroom2018", "Classroom or preschool group room", "Schul- oder Kita-Gruppenraum"),
    choice("lectureHallAuditorium2018", "Lecture hall or auditorium", "Hörsaal oder Auditorium"),
    choice("patientBedroom2018", "Patient bedroom", "Patientenzimmer"),
    choice("hotelRoom2018", "Hotel bedroom", "Hotelzimmer"),
    choice("canteen2018", "Canteen", "Kantine"),
    choice("restaurant2018", "Restaurant dining room", "Restaurantgastraum"),
    choice("commercialKitchen2018", "Commercial kitchen", "Gewerbeküche"),
    choice("kitchenSupport2018", "Kitchen preparation or storage", "Küchenvorbereitung oder -lager"),
    choice("washrooms2018", "Non-residential washrooms", "Sanitärbereich im Nichtwohngebäude"),
    choice("otherOccupiedRoom2018", "Other occupied room", "Sonstiger Aufenthaltsraum"),
    choice("ancillaryRoom2018", "Ancillary room without regular occupancy", "Nebenraum ohne regelmäßigen Aufenthalt"),
    choice("circulation2018", "Building circulation", "Verkehrsfläche"),
    choice("storageTechnicalArchive2018", "Storage, plant or archive room", "Lager-, Technik- oder Archivraum"),
    choice("dataCentre2018", "Data centre", "Rechenzentrum"),
    choice("industrialHeavyWork2018", "Industrial hall, heavy work", "Gewerbehalle mit schwerer Arbeit"),
    choice("industrialMediumWork2018", "Industrial hall, moderate work", "Gewerbehalle mit mittelschwerer Arbeit"),
    choice("industrialLightWork2018", "Industrial hall, light work", "Gewerbehalle mit leichter Arbeit"),
    choice("spectatorArea2018", "Spectator area", "Zuschauerbereich"),
    choice("theatreFoyer2018", "Theatre foyer", "Theaterfoyer"),
    choice("theatreStage2018", "Theatre stage", "Theaterbühne"),
    choice("exhibitionAndCongress2018", "Trade fair or conference venue", "Messe- oder Kongressbereich"),
    choice("museumConservation2018", "Museum or exhibition space with conservation requirements", "Museum oder Ausstellung mit konservatorischen Anforderungen"),
    choice("libraryReading2018", "Library reading room", "Bibliothekslesesaal"),
    choice("libraryOpenAccess2018", "Library open-shelf area", "Freihandbereich der Bibliothek"),
    choice("libraryStorage2018", "Library stacks or storage", "Bibliotheksmagazin oder Depot"),
    choice("sportsHall2018", "Sports hall without spectator seating", "Sporthalle ohne Zuschauerbereich"),
    choice("privateCarPark2018", "Office or private parking garage", "Parkhaus für Büro- oder Privatnutzung"),
    choice("publicCarPark2018", "Public parking garage", "Öffentliches Parkhaus"),
    choice("sauna2018", "Sauna area", "Saunabereich"),
    choice("fitness2018", "Fitness room", "Fitnessraum"),
    choice("laboratory2018", "Laboratory", "Labor"),
    choice("diagnosisTreatment2018", "Examination or treatment room", "Untersuchungs- oder Behandlungsraum"),
    choice("specialistCare2018", "Specialist care area", "Spezialpflegebereich"),
    choice("generalCareCirculation2018", "Circulation of a general ward", "Verkehrsflächen im allgemeinen Pflegebereich"),
    choice("healthcarePractice2018", "Medical or therapy practice", "Arzt- oder Therapiepraxis"),
    choice("logisticsHall2018", "Warehouse or logistics hall", "Lager- oder Logistikhalle"),
];
/// 🧱 DIN V 18599-2 Wärmespeicherklassen (wire codes used in zone.thermalMassClass).
const THERMAL_MASS_CLASS: &[NormFieldChoice] = &[
    choice("Light", "Light (50 Wh/(m²·K))", "Leicht (50 Wh/(m²·K))"),
    choice("Medium", "Medium (90 Wh/(m²·K))", "Mittel (90 Wh/(m²·K))"),
    choice("Heavy", "Heavy (130 Wh/(m²·K))", "Schwer (130 Wh/(m²·K))"),
    choice("Custom", "Custom value", "Benutzerdefinierter Wert"),
];

/// 📅️ One month of a climate list: its label, limits and step, with the Potsdam reference value beside the input.
const fn month(label: FieldLabel, reference: FieldLabel, unit: UnitId, limits: (f64, f64), step: f64) -> FieldSpec {
    FieldSpec { label, help: Some(reference), clause: Some(ClauseRef { family: "DIN V 18599-10:2018-09", part: "10", section: "7.1, Table E.6" }), range: Some(FieldRange::new(limits.0, limits.1)), step: Some(step), precision: 2, ..FieldSpec::quantity("", "", unit) }
}

const fn outdoor_temperature(en: &'static str, de: &'static str, reference_en: &'static str, reference_de: &'static str) -> FieldSpec {
    month(FieldLabel::new(en, de), FieldLabel::new(reference_en, reference_de), UnitId::Celsius, OUTDOOR_TEMPERATURE_LIMITS_C, 0.1)
}

const fn horizontal_irradiance(en: &'static str, de: &'static str, reference_en: &'static str, reference_de: &'static str) -> FieldSpec {
    month(FieldLabel::new(en, de), FieldLabel::new(reference_en, reference_de), UnitId::WattPerSquareMetre, HORIZONTAL_IRRADIANCE_LIMITS_W_M2, 1.0)
}

const TABLE: &[(&str, FieldSpec)] = &[
    ("buildingCategory", FieldSpec::choice("Building category", "Gebäudekategorie", BUILDING_CATEGORY)),
    ("attachment", FieldSpec::choice("Attachment", "Anbauart", ATTACHMENT)),
    ("useClass", FieldSpec::choice("Use class", "Nutzungsklasse", USE_CLASS)),
    ("method", FieldSpec::choice("Calculation method", "Berechnungsverfahren", METHOD)),
    ("netFloorAreaM2", FieldSpec::quantity("Net floor area", "Nettogrundfläche", UnitId::SquareMetre)),
    ("heatedVolumeM3", FieldSpec::quantity("Heated volume", "Beheiztes Volumen", UnitId::CubicMetre)),
    ("gegQpFactor", FieldSpec::new("GEG QP factor", "GEG-QP-Faktor")),
    ("deltaUWbWM2k", FieldSpec::quantity("Thermal-bridge surcharge ΔU_WB", "Wärmebrückenzuschlag ΔU_WB", UnitId::WattPerSquareMetreKelvin)),
    ("automationClass", FieldSpec::choice("Automation class", "Automationsklasse", AUTOMATION)),
    ("constructionState", FieldSpec::choice("Construction state", "Bauzustand", CONSTRUCTION_STATE)),
    ("airTreatmentEvidence", FieldSpec::new("Air-treatment evidence", "Luftaufbereitungsnachweis")),
    ("airTreatmentEvidence.period", FieldSpec::new("Period", "Zeitraum")),
    ("airTreatmentEvidence.process", FieldSpec::new("Process", "Prozess")),
    ("airTreatmentEvidence.indicatorKwhPerM3H", FieldSpec::new("Energy indicator (kWh/(m³/h))", "Energiekennwert (kWh/(m³/h))")),
    ("airTreatmentEvidence.airflowM3H", FieldSpec::new("Supply airflow (m³/h)", "Zuluftvolumenstrom (m³/h)")),
    ("airTreatmentEvidence.indicatorReference", FieldSpec::new("Indicator source", "Kennwertquelle")),
    ("airTreatmentEvidence.airflowReference", FieldSpec::new("Airflow source", "Volumenstromquelle")),
    ("thermalBridgeCorrection", FieldSpec::new("Thermal-bridge correction", "Wärmebrückenkorrektur")),
    ("thermalBridgeCorrection.category", FieldSpec::new("Category", "Kategorie")),
    ("thermalBridgeCorrection.coverageConfirmed", FieldSpec::new("Coverage confirmed", "Abdeckung bestätigt")),
    ("thermalBridgeCorrection.bridges", FieldSpec::new("Corrected thermal bridges", "Korrigierte Wärmebrücken")),
    ("heating", FieldSpec::new("Heating system", "Heizungsanlage")),
    ("heating.generationEfficiency", FieldSpec::new("Heating generation efficiency", "Heizung Erzeugerwirkungsgrad")),
    ("heating.distributionEfficiency", FieldSpec::new("Heating distribution efficiency", "Heizung Verteilwirkungsgrad")),
    ("heating.storageEfficiency", FieldSpec::new("Heating storage efficiency", "Heizung Speicherwirkungsgrad")),
    ("heating.transferEfficiency", FieldSpec::new("Heating transfer efficiency", "Heizung Übergabewirkungsgrad")),
    ("heating.energyCarrier", FieldSpec::choice("Heating energy carrier", "Heizung Energieträger", ENERGY_CARRIER)),
    ("dhw", FieldSpec::new("Domestic hot water", "Trinkwarmwasser")),
    ("dhw.dwellingCount", FieldSpec::new("Number of dwellings", "Anzahl der Wohneinheiten")),
    ("dhw.specificDemandKwhPersonA", FieldSpec::quantity("DHW specific demand", "TWW-spezifischer Bedarf", UnitId::KilowattHourPerPersonYear)),
    ("dhw.storageLossKwhA", FieldSpec::quantity("DHW storage loss", "TWW-Speicherverlust", UnitId::KilowattHourPerYear)),
    ("dhw.distributionLossKwhA", FieldSpec::quantity("DHW distribution loss", "TWW-Verteilverlust", UnitId::KilowattHourPerYear)),
    ("dhw.energyCarrier", FieldSpec::choice("DHW energy carrier", "TWW-Energieträger", ENERGY_CARRIER)),
    ("ventilation", FieldSpec::new("Ventilation", "Lüftung")),
    ("ventilation.airflowM3H", FieldSpec::quantity("Ventilation airflow", "Lüftungsvolumenstrom", UnitId::CubicMetrePerHour)),
    ("ventilation.heatRecoveryEta", FieldSpec::new("Heat recovery efficiency", "Wärmerückgewinnungsgrad")),
    ("ventilation.fanPowerW", FieldSpec::quantity("Fan power", "Ventilatorleistung", UnitId::Watt)),
    ("cooling", FieldSpec::new("Cooling", "Kühlung")),
    ("cooling.plant", FieldSpec::new("Cooling plant", "Kühlanlage")),
    ("cooling.plant.eer", FieldSpec::new("Cooling EER", "Kühlung EER")),
    ("cooling.plant.energyCarrier", FieldSpec::choice("Cooling energy carrier", "Kühlung Energieträger", ENERGY_CARRIER)),
    ("lighting", FieldSpec::new("Lighting", "Beleuchtung")),
    ("lighting.controlFactor", FieldSpec::new("Lighting control factor", "Beleuchtungssteuerungsfaktor")),
    ("renewables", FieldSpec::new("Renewables", "Erneuerbare")),
    ("renewables.pvAreaM2", FieldSpec::quantity("PV area", "PV-Fläche", UnitId::SquareMetre)),
    ("renewables.pvEfficiency", FieldSpec::new("PV efficiency", "PV-Wirkungsgrad")),
    ("renewables.pvMonthly", FieldSpec::new("Monthly photovoltaic evidence", "Monatlicher Photovoltaiknachweis")),
    ("renewables.pvMonthly.meanPeakPowerKw", FieldSpec::new("PV mean peak power (kW)", "Mittlere PV-Peakleistung (kW)")),
    ("renewables.pvMonthly.performanceFactor", FieldSpec::new("PV system performance factor", "PV-Systemleistungsfaktor")),
    ("renewables.pvMonthly.planeIrradiationKwhM2", FieldSpec::new("Monthly irradiation on the module plane (kWh/m²)", "Monatliche Bestrahlung in Modulebene (kWh/m²)")),
    ("renewables.windProduction", FieldSpec::new("Wind production evidence", "Nachweis des Windstromertrags")),
    ("renewables.windProduction.nearBuilding", FieldSpec::new("Building-associated turbine", "Gebäudenahe Anlage")),
    ("renewables.windProduction.hubHeightM", FieldSpec::new("Hub height (m)", "Nabenhöhe (m)")),
    ("renewables.windProduction.heightExponent", FieldSpec::new("Terrain height exponent", "Geländeabhängiger Höhenexponent")),
    ("renewables.windProduction.ratedPowerKw", FieldSpec::new("Rated net power (kW)", "Nettonennleistung (kW)")),
    ("renewables.windProduction.windSpeedAt10mMps", FieldSpec::new("Monthly mean wind speed at 10 m (m/s)", "Monatsmittel der Windgeschwindigkeit in 10 m Höhe (m/s)")),
    ("renewables.windProduction.windSource", FieldSpec::new("Wind data reference", "Winddatennachweis")),
    ("renewables.windProduction.powerSource", FieldSpec::new("Power-curve reference", "Kennliniennachweis")),
    ("renewables.windProduction.powerClasses", FieldSpec::new("Net power classes", "Netto-Leistungsklassen")),
    ("renewables.heatLedCogeneration", FieldSpec::new("Annual cogeneration evidence", "Jährlicher KWK-Nachweis")),
    ("renewables.heatLedCogeneration.heatLed", FieldSpec::new("Heat-led operation", "Wärmegeführter Betrieb")),
    ("renewables.heatLedCogeneration.annualDeliveredHeatKwh", FieldSpec::new("Annual delivered heat (kWh/a)", "Gelieferte Jahreswärme (kWh/a)")),
    ("renewables.heatLedCogeneration.networkEfficiency", FieldSpec::new("Network efficiency", "Nutzungsgrad des Wärmenetzes")),
    ("renewables.heatLedCogeneration.cogenerationHeatShare", FieldSpec::new("Cogeneration heat share", "KWK-Anteil an der Wärme")),
    ("renewables.heatLedCogeneration.electricityToHeatRatio", FieldSpec::new("Electricity-to-heat ratio", "Stromkennzahl")),
    ("renewables.heatLedCogeneration.cogenerationTotalEfficiency", FieldSpec::new("Total cogeneration efficiency", "Gesamtnutzungsgrad der KWK-Anlage")),
    ("renewables.heatLedCogeneration.peakHeatEfficiency", FieldSpec::new("Peak heat generator efficiency", "Nutzungsgrad des Spitzenlasterzeugers")),
    ("renewables.heatLedCogeneration.reference", FieldSpec::new("Design reference", "Planungsnachweis")),
    ("renewables.solarThermalKwhA", FieldSpec::quantity("Solar thermal yield", "Solarthermie-Ertrag", UnitId::KilowattHourPerYear)),
    ("climate", FieldSpec::new("Monthly climate", "Monatsklima")),
    ("climate.thetaEC", FieldSpec::quantity("Monthly mean outdoor temperature θ_e", "Monatsmittelwert der Außentemperatur θ_e", UnitId::Celsius)),
    ("climate.thetaEC[0]", outdoor_temperature("January θ_e", "Januar θ_e", "Potsdam reference climate: 1 °C", "Potsdamer Referenzklima: 1 °C")),
    ("climate.thetaEC[1]", outdoor_temperature("February θ_e", "Februar θ_e", "Potsdam reference climate: 1.9 °C", "Potsdamer Referenzklima: 1,9 °C")),
    ("climate.thetaEC[2]", outdoor_temperature("March θ_e", "März θ_e", "Potsdam reference climate: 4.7 °C", "Potsdamer Referenzklima: 4,7 °C")),
    ("climate.thetaEC[3]", outdoor_temperature("April θ_e", "April θ_e", "Potsdam reference climate: 9.2 °C", "Potsdamer Referenzklima: 9,2 °C")),
    ("climate.thetaEC[4]", outdoor_temperature("May θ_e", "Mai θ_e", "Potsdam reference climate: 14.1 °C", "Potsdamer Referenzklima: 14,1 °C")),
    ("climate.thetaEC[5]", outdoor_temperature("June θ_e", "Juni θ_e", "Potsdam reference climate: 16.7 °C", "Potsdamer Referenzklima: 16,7 °C")),
    ("climate.thetaEC[6]", outdoor_temperature("July θ_e", "Juli θ_e", "Potsdam reference climate: 19 °C", "Potsdamer Referenzklima: 19 °C")),
    ("climate.thetaEC[7]", outdoor_temperature("August θ_e", "August θ_e", "Potsdam reference climate: 18.6 °C", "Potsdamer Referenzklima: 18,6 °C")),
    ("climate.thetaEC[8]", outdoor_temperature("September θ_e", "September θ_e", "Potsdam reference climate: 14.3 °C", "Potsdamer Referenzklima: 14,3 °C")),
    ("climate.thetaEC[9]", outdoor_temperature("October θ_e", "Oktober θ_e", "Potsdam reference climate: 9.5 °C", "Potsdamer Referenzklima: 9,5 °C")),
    ("climate.thetaEC[10]", outdoor_temperature("November θ_e", "November θ_e", "Potsdam reference climate: 4.1 °C", "Potsdamer Referenzklima: 4,1 °C")),
    ("climate.thetaEC[11]", outdoor_temperature("December θ_e", "Dezember θ_e", "Potsdam reference climate: 0.9 °C", "Potsdamer Referenzklima: 0,9 °C")),
    ("climate.gHWM2", FieldSpec::quantity("Monthly mean global irradiance on the horizontal", "Monatsmittelwert der Globalstrahlung auf die Horizontale", UnitId::WattPerSquareMetre)),
    ("climate.gHWM2[0]", horizontal_irradiance("January G_h", "Januar G_h", "Potsdam reference climate: 29 W/m²", "Potsdamer Referenzklima: 29 W/m²")),
    ("climate.gHWM2[1]", horizontal_irradiance("February G_h", "Februar G_h", "Potsdam reference climate: 44 W/m²", "Potsdamer Referenzklima: 44 W/m²")),
    ("climate.gHWM2[2]", horizontal_irradiance("March G_h", "März G_h", "Potsdam reference climate: 97 W/m²", "Potsdamer Referenzklima: 97 W/m²")),
    ("climate.gHWM2[3]", horizontal_irradiance("April G_h", "April G_h", "Potsdam reference climate: 189 W/m²", "Potsdamer Referenzklima: 189 W/m²")),
    ("climate.gHWM2[4]", horizontal_irradiance("May G_h", "Mai G_h", "Potsdam reference climate: 221 W/m²", "Potsdamer Referenzklima: 221 W/m²")),
    ("climate.gHWM2[5]", horizontal_irradiance("June G_h", "Juni G_h", "Potsdam reference climate: 241 W/m²", "Potsdamer Referenzklima: 241 W/m²")),
    ("climate.gHWM2[6]", horizontal_irradiance("July G_h", "Juli G_h", "Potsdam reference climate: 210 W/m²", "Potsdamer Referenzklima: 210 W/m²")),
    ("climate.gHWM2[7]", horizontal_irradiance("August G_h", "August G_h", "Potsdam reference climate: 180 W/m²", "Potsdamer Referenzklima: 180 W/m²")),
    ("climate.gHWM2[8]", horizontal_irradiance("September G_h", "September G_h", "Potsdam reference climate: 127 W/m²", "Potsdamer Referenzklima: 127 W/m²")),
    ("climate.gHWM2[9]", horizontal_irradiance("October G_h", "Oktober G_h", "Potsdam reference climate: 77 W/m²", "Potsdamer Referenzklima: 77 W/m²")),
    ("climate.gHWM2[10]", horizontal_irradiance("November G_h", "November G_h", "Potsdam reference climate: 31 W/m²", "Potsdamer Referenzklima: 31 W/m²")),
    ("climate.gHWM2[11]", horizontal_irradiance("December G_h", "Dezember G_h", "Potsdam reference climate: 17 W/m²", "Potsdamer Referenzklima: 17 W/m²")),
    ("climateTable", FieldSpec::new("Climate table", "Klimatabelle")),
    ("climateTable.childId", FieldSpec::new("Climate table id", "Klimatabellen-ID")),
    ("climateTable.target", FieldSpec::new("Climate table target", "Klimatabellen-Ziel")),
    ("climateTable.target.artifactId", FieldSpec::new("Climate table artifact id", "Klimatabellen-Artifact-ID")),
    ("climateTable.target.dialect", FieldSpec::new("Climate table dialect", "Klimatabellen-Dialekt")),
    ("climateTable.target.dialect.artifactKind", FieldSpec::new("Climate table artifact kind", "Klimatabellen-Artifact-Art")),
    ("climateTable.target.dialect.standard", FieldSpec::new("Climate table standard", "Klimatabellen-Standard")),
    ("climateTable.target.dialect.subset", FieldSpec::new("Climate table subset", "Klimatabellen-Teilmenge")),
    ("elements", FieldSpec::new("Envelope elements", "Hüllflächenbauteile")),
    ("elements[].id", FieldSpec::new("Element id", "Bauteil-ID")),
    ("elements[].kind", FieldSpec::choice("Element kind", "Bauteilart", ELEMENT_KIND)),
    ("elements[].zoneId", FieldSpec::new("Zone id", "Zonen-ID")),
    ("elements[].areaM2", FieldSpec::quantity("Area", "Fläche", UnitId::SquareMetre)),
    ("elements[].uValueWM2k", FieldSpec::quantity("U-value", "U-Wert", UnitId::WattPerSquareMetreKelvin)),
    ("elements[].orientationDeg", FieldSpec::quantity("Orientation", "Orientierung", UnitId::Degree)),
    ("elements[].tiltDeg", FieldSpec::quantity("Tilt", "Neigung", UnitId::Degree)),
    ("elements[].gValue", FieldSpec::new("g-value", "g-Wert")),
    ("elements[].fc", FieldSpec::new("Shading factor Fc", "Abminderungsfaktor Fc")),
    ("elements[].transparentAreaRatio", FieldSpec::new("Transparent area ratio", "Transparenter Flächenanteil")),
    ("elements[].adjacency", FieldSpec::choice("Adjacency", "Angrenzung", ADJACENCY)),
    ("elements[].labelEn", FieldSpec::new("Label (EN)", "Bezeichnung (EN)")),
    ("elements[].labelDe", FieldSpec::new("Label (DE)", "Bezeichnung (DE)")),
    ("zones", FieldSpec::new("Zones", "Zonen")),
    ("zones[].id", FieldSpec::new("Zone id", "Zonen-ID")),
    ("zones[].usageProfile", FieldSpec::choice("Usage profile", "Nutzungsprofil", USAGE_PROFILE)),
    ("zones[].fanSchedule", FieldSpec::choice("Ventilation operating schedule", "Lüftungsbetriebszeit", FAN_SCHEDULE)),
    ("zones[].occupancyProfile", FieldSpec::choice("Occupancy profile", "Nutzungszeitprofil", OCCUPANCY_PROFILE)),
    ("zones[].facadeDaylight", FieldSpec::new("Façade daylight evidence", "Fassaden-Tageslichtnachweis")),
    ("zones[].facadeDaylight.roomDepthM", FieldSpec::new("Room depth (m)", "Raumtiefe (m)")),
    ("zones[].facadeDaylight.roomWidthM", FieldSpec::new("Room width (m)", "Raumbreite (m)")),
    ("zones[].facadeDaylight.openingWidthM", FieldSpec::new("Opening width (m)", "Öffnungsbreite (m)")),
    ("zones[].facadeDaylight.lintelHeightM", FieldSpec::new("Lintel height (m)", "Sturzhöhe (m)")),
    ("zones[].facadeDaylight.workPlaneHeightM", FieldSpec::new("Work-plane height (m)", "Höhe der Nutzebene (m)")),
    ("zones[].facadeDaylight.allowExtendedDepth", FieldSpec::new("Allow extended daylight depth", "Erweiterte Tageslichttiefe zulassen")),
    ("zones[].facadeDaylight.reference", FieldSpec::new("Measurement reference", "Messnachweis")),
    ("zones[].lightingRoomIndex", FieldSpec::new("Artificial-light room geometry", "Kunstlicht-Raumgeometrie")),
    ("zones[].lightingRoomIndex.roomLengthM", FieldSpec::new("Room length (m)", "Raumlänge (m)")),
    ("zones[].lightingRoomIndex.roomWidthM", FieldSpec::new("Room width (m)", "Raumbreite (m)")),
    ("zones[].lightingRoomIndex.luminaireHeightM", FieldSpec::new("Luminaire-plane height (m)", "Höhe der Leuchtenebene (m)")),
    ("zones[].lightingRoomIndex.workPlaneHeightM", FieldSpec::new("Work-plane height (m)", "Höhe der Nutzebene (m)")),
    ("zones[].lightingRoomIndex.reference", FieldSpec::new("Measurement reference", "Messnachweis")),
    ("zones[].areaM2", FieldSpec::quantity("Zone area", "Zonenfläche", UnitId::SquareMetre)),
    ("zones[].volumeM3", FieldSpec::quantity("Zone volume", "Zonenvolumen", UnitId::CubicMetre)),
    ("zones[].thetaIHeatC", FieldSpec::quantity("Indoor heating setpoint", "Heizsolltemperatur", UnitId::Celsius)),
    ("zones[].thetaICoolC", FieldSpec::quantity("Indoor cooling setpoint", "Kühlsolltemperatur", UnitId::Celsius)),
    ("zones[].occupants", FieldSpec::new("Occupants", "Personen")),
    ("zones[].internalGainsWM2", FieldSpec::quantity("Entered internal gains", "Eingegebene interne Wärmegewinne", UnitId::WattPerSquareMetre)),
    ("zones[].lightingPowerWM2", FieldSpec::quantity("Zone lighting power", "Zonenbeleuchtungsleistung", UnitId::WattPerSquareMetre)),
    ("zones[].thermalMassClass", FieldSpec::choice("Thermal mass class", "Wärmespeicherklasse", THERMAL_MASS_CLASS)),
    ("zones[].cWirkWhM2k", FieldSpec::new("Custom effective heat capacity C_wirk [Wh/(m²·K)]", "Expliziter Wert C_wirk [Wh/(m²·K)]")),
    ("zones[].labelEn", FieldSpec::new("Label (EN)", "Bezeichnung (EN)")),
    ("zones[].labelDe", FieldSpec::new("Label (DE)", "Bezeichnung (DE)")),
];

/// 🏷️ Exact-path / wildcard metadata for the din18599 document editor.
fn describe_din18599_field(path: &str) -> Option<FieldSpec> {
    lookup_norm_field_meta(TABLE, path)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️field-meta-coverage/🦀️.rs"]
mod field_meta_coverage;

/// 🛡️ Descriptive field metadata admitted by the family's actual native setter vocabulary.
pub fn din18599_field_meta(path: &str) -> Option<FieldSpec> {
    semio_s_plugin_norm_app_surface::admit_list_meta(
        semio_s_plugin_norm_app_surface::admit_field_meta(
        describe_din18599_field(path),
        semio_s_artifact_norm_din18599_mutations::can_set_field(path),
        ),
        semio_s_artifact_norm_din18599_mutations::EDIT_RULES.can_insert_item(path),
        semio_s_artifact_norm_din18599_mutations::can_remove_item(path),
    )
}
