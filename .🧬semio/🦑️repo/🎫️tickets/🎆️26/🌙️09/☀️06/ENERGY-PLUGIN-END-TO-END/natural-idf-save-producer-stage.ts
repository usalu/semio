import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
const pin = JSON.parse(readFileSync(new URL("./natural-idf-save-producer-pin.json", import.meta.url), "utf8")) as Record<string, string>;
const replacements: [number, string, string][] = [
  [
    0,
    "/// 📨️ Writes the natural Save file when IDF represents the authored model and its links.\npub fn serialize_bytes(snapshot: &crate::snapshot::EnergyModelSnapshot) -> Result<Vec<u8>, String> {\n    if snapshot.referenced_model.get().is_some() || snapshot.weather_link.get().is_some() || snapshot.portable_weather.get().is_some() {\n        return Err(\"IDF cannot preserve links or embedded data. In Export model, choose JSON. / IDF kann Verknüpfungen oder eingebettete Daten nicht erhalten. Wählen Sie unter Modell exportieren JSON.\".into());\n    }\n    let document = crate::epjson::serialize_noticed(snapshot).map_err(|error| error.to_string())?;\n    if !document.notices.is_empty() {\n        return Err(\"Saving as IDF would omit or adjust authored settings. Use Export model to review the IDF conversion or choose JSON. / Beim Speichern als IDF gehen Einstellungen verloren oder werden angepasst. Prüfen Sie unter Modell exportieren die IDF-Umwandlung oder wählen Sie JSON.\".into());\n    }\n    write_document(&document.value).map(String::into_bytes)\n}\n",
    "/// 🚫️ Refusal to write a natural IDF file, distinct from an encoder failure.\n#[derive(Debug, PartialEq, Eq)]\npub enum NaturalIdfError { Loss, Encoding(String) }\n\nimpl std::fmt::Display for NaturalIdfError {\n    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n        match self { Self::Loss => formatter.write_str(\"natural IDF would lose authored data\"), Self::Encoding(detail) => formatter.write_str(detail) }\n    }\n}\n\nimpl std::error::Error for NaturalIdfError {}\n\n/// 📨️ Writes the natural Save file when IDF represents the authored model and its links.\npub fn serialize_bytes(snapshot: &crate::snapshot::EnergyModelSnapshot) -> Result<Vec<u8>, NaturalIdfError> {\n    if snapshot.referenced_model.get().is_some() || snapshot.weather_link.get().is_some() || snapshot.portable_weather.get().is_some() {\n        return Err(NaturalIdfError::Loss);\n    }\n    let document = crate::epjson::serialize_noticed(snapshot).map_err(|error| NaturalIdfError::Encoding(error.to_string()))?;\n    if !document.notices.is_empty() {\n        return Err(NaturalIdfError::Loss);\n    }\n    write_document(&document.value).map(String::into_bytes).map_err(NaturalIdfError::Encoding)\n}\n"
  ],
  [
    1,
    "semio_s_artifact_energy_model_export::idf::serialize_bytes(snapshot).map_err(|detail| semio_plugin::MediaError::Payload(\"artifact:native\".into(), detail))",
    "semio_s_artifact_energy_model_export::idf::serialize_bytes(snapshot).map_err(|error| match error {\n            semio_s_artifact_energy_model_export::idf::NaturalIdfError::Loss => semio_plugin::MediaError::declared(natural_file::NATURAL_IDF_LOSS_CODE.to_owned(), Vec::new()).unwrap(),\n            semio_s_artifact_energy_model_export::idf::NaturalIdfError::Encoding(detail) => semio_plugin::MediaError::Payload(\"artifact:native\".into(), detail),\n        })"
  ],
  [
    2,
    "let idf = crate::export::idf::serialize_bytes(&snapshot).unwrap_err();",
    "let idf = crate::export::idf::serialize_bytes(&snapshot).unwrap_err().to_string();"
  ],
  [
    3,
    "assert!(ordinary.unwrap_err().contains(\"links or embedded data\"));",
    "assert_eq!(ordinary.unwrap_err(), crate::export::idf::NaturalIdfError::Loss);"
  ],
  [
    3,
    "assert!(ordinary.unwrap_err().contains(\"authored settings\"));",
    "assert_eq!(ordinary.unwrap_err(), crate::export::idf::NaturalIdfError::Loss);"
  ]
];
export function build() {
  const files = Object.entries(pin).map(([path, hash]) => {
    const before = readFileSync(path, "utf8");
    if (createHash("sha256").update(before).digest("hex") !== hash) throw Error(`producer preimage drift: ${path}`);
    return { path, before, after: before };
  });
  for (const [index, before, after] of replacements) {
    const file = files[index];
    if (file.after.split(before).length !== 2) throw Error(`producer anchor drift: ${file.path}`);
    file.after = file.after.replace(before, after);
  }
  return files;
}
