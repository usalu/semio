//! 🗂️ The names of the lists of an EN 1991 document as the editor labels them, for the texts of the checks.

/// 🗂️ Every list of the document: its stored name, English and German.
pub const LIST_NAMES: [(&str, &str, &str); 35] = [
    ("floors", "Floor areas", "Geschossflächen"),
    ("selfWeightElements", "Self-weight elements", "Eigengewichtselemente"),
    ("roofs", "Roof areas", "Dachflächen"),
    ("windFaces", "Wind faces", "Windflächen"),
    ("accidentalCases", "Accidental cases", "Außergewöhnliche Fälle"),
    ("bridgeLanes", "Bridge lanes", "Fahrstreifen"),
    ("constructionStages", "Construction stages", "Bauzustände"),
    ("roofSurfaces", "Roof surfaces", "Dachflächen (je Fassade)"),
    ("placements", "Placements", "Platzierungen"),
    ("specialVehicles", "Special vehicles", "Sonderfahrzeuge"),
    ("windBridges", "Wind on bridges", "Wind auf Brücken"),
    ("dynamicElements", "Dynamic elements", "Dynamische Bauteile"),
    ("impactActions", "Impact actions", "Anpralllasten"),
    ("internalExplosions", "Internal explosions", "Innere Explosionen"),
    ("thermalSections", "Thermal sections", "Temperaturquerschnitte"),
    ("cases", "Design cases", "Bemessungsfälle"),
    ("helicopterLandings", "Helicopter landings", "Hubschrauberlandungen"),
    ("tieRuns", "Tie runs", "Zugglieder"),
    ("constructionLoads", "Construction loads", "Bauzustandslasten"),
    ("fallingLoads", "Falling loads", "Herabfallende Lasten"),
    ("executionImperfections", "Execution imperfections", "Ausführungsimperfektionen"),
    ("derailmentCases", "Derailment cases", "Entgleisungsfälle"),
    ("craneHoists", "Crane hoists", "Kranhubwerke"),
    ("footbridges", "Footbridges", "Fußgängerbrücken"),
    ("railDynamics", "Rail dynamic factors", "Dynamische Beiwerte Eisenbahn"),
    ("loadDispersals", "Load dispersals", "Lastausbreitungen"),
    ("bulkSolids", "Bulk solids", "Schüttgüter"),
    ("rotatingMachines", "Rotating machines", "Rotierende Maschinen"),
    ("dustExplosions", "Dust explosions", "Staubexplosionen"),
    ("railLoadGroups", "Rail load groups", "Eisenbahn-Lastgruppen"),
    ("railDerailments", "Rail derailments", "Eisenbahn-Entgleisungen"),
    ("fatigueModels", "Fatigue load models", "Ermüdungslastmodelle"),
    ("supportCollisions", "Support collisions", "Anpralle an Stützen"),
    ("localFires", "Localised fires", "Lokale Brände"),
    ("snowGuards", "Snow guards", "Schneefanggitter"),
];

/// 🗨️ What a reader sees of the list stored as `list`, in English and German.
pub fn of(list: &str) -> (&'static str, &'static str) {
    LIST_NAMES.iter().find(|(stored, _, _)| *stored == list).map_or(("this list", "diese Liste"), |(_, en, de)| (*en, *de))
}
