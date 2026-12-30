"""🧩 Generate an exact-live detached epJSON export overlay; never write product paths."""
from pathlib import Path
import difflib
D=Path(__file__).parent
root=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
ep=root/"🚪️io/📤️export/🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any"
encoder=ep/"🧬️encoder/🦀️.rs";bridge=ep/"🌉️bridge/🦀️.rs";editor=root/"✏️editor/🔀️file-transfer/🦀️.rs";owner=ep/"🧬️encoder/🌬️cav/🦀️.rs"
def once(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b,1)
old=encoder.read_text();new=once(old,"use semio_framework_diagnostic::notice::Notice;","use semio_framework_diagnostic::notice::Notice;\n\n#[path = \"🌬️cav/🦀️.rs\"]\nmod cav_export;")
a="    report_unwritten(model, &mut diagnostics);"
b="""    let has_air = !model.air_loops.is_empty() || !model.air_system_designs.is_empty();
    let cav_written = has_air && match cav_export::write_cav(&mut document, model) {
        Ok(()) => true,
        Err(_) => {
            diagnostics.push(notice("epjson.air-system-unsupported", "AirLoopHVAC", "central air", "cannot be represented without losing central air topology or references; save the Energy model as JSON", "kann ohne Verlust der zentralen Lüftungstopologie oder Verweise nicht dargestellt werden; speichern Sie das Energiemodell als JSON"));
            false
        }
    };
    report_unwritten(model, &mut diagnostics, cav_written);"""
new=once(new,a,b)
new=once(new,"fn report_unwritten(model: &Model, diagnostics: &mut Vec<Notice>) {\n    for design in &model.air_system_designs {","fn report_unwritten(model: &Model, diagnostics: &mut Vec<Notice>, cav_written: bool) {\n    for design in model.air_system_designs.iter().filter(|_| !cav_written) {")
new=once(new,'    unwritten("SetpointManager", model.setpoint_managers.iter().map(|row| entity_name("SetpointManager", row.id, &row.name)).collect());','    if !cav_written { unwritten("SetpointManager", model.setpoint_managers.iter().map(|row| entity_name("SetpointManager", row.id, &row.name)).collect()); }')
new=once(new,'    unwritten("AirLoop", model.air_loops.iter().map(|row| entity_name("AirLoop", row.id, &row.name)).collect());','    if !cav_written { unwritten("AirLoop", model.air_loops.iter().map(|row| entity_name("AirLoop", row.id, &row.name)).collect()); }')
new=once(new,'        if zone.conditioned && !model.ideal_loads.iter().any(|system| system.zone_id == zone.id) {','        if zone.conditioned && !cav_written && !model.ideal_loads.iter().any(|system| system.zone_id == zone.id) {')
new += "\n#[cfg(test)]\n#[path = \"🧪️cav/🦀️.rs\"]\nmod cav_tests;\n"
tests=ep/"🧬️encoder/🧪️cav/🦀️.rs"
changes=[(encoder,old,new),(owner,None,(D/"central-air-export-owner.rs").read_text()),(tests,None,(D/"central-air-export-live-tests.rs").read_text())]
old=bridge.read_text();new=old
start=new.index("fn require_central_air_supported(");end=new.index("fn refusal_detail(",start)
new=new[:start]+new[end:]
new=once(new,"    require_central_air_supported(&model).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error, semio_framework_diagnostic::TextSpan::at(1, 1)))?;\n","")
new=once(new,"    require_central_air_supported(&model).map_err(str::to_string)?;\n","")
changes.append((bridge,old,new))
old=editor.read_text();new=once(old,'    if matches!(format, "idf" | "epjson") && (!model.air_loops.is_empty() || !model.air_system_designs.is_empty()) {','    let has_air = !model.air_loops.is_empty() || !model.air_system_designs.is_empty();\n    if format == "idf" && has_air {')
a="""        "epjson" => {
            notes = locale.map(|locale| energyplus_notes(snapshot, locale)).transpose()?.unwrap_or_default();
            text_download(format!("{stem}.epjson"), "application/json", export::epjson::serialize_bytes(snapshot).map_err(|error| written(&error))?)?
        }"""
b="""        "epjson" => {
            let bytes = export::epjson::serialize_bytes(snapshot).map_err(|error| if has_air {
                refusal(CENTRAL_AIR_EXPORT_CODE, CENTRAL_AIR_EXPORT_EN.replace("{format}", format), CENTRAL_AIR_EXPORT_DE.replace("{format}", format)).with_param("format", format)
            } else { written(&error) })?;
            notes = locale.map(|locale| energyplus_notes(snapshot, locale)).transpose()?.unwrap_or_default();
            text_download(format!("{stem}.epjson"), "application/json", bytes)?
        }"""
new=once(new,a,b)
changes.append((editor,old,new))
idf=root/"🚪️io/📤️export/⚡️idf/🦀️.rs"
old=idf.read_text();new=once(old,"/// 🏭️ Converts a native model", """fn require_idf_air_supported(document: &semio_framework_pack_json::Value) -> Result<(), String> {
    if document.get("AirLoopHVAC").is_some() {
        return Err("This IDF export cannot yet preserve central air. Save the Energy model as JSON. / Dieser IDF-Export kann die zentrale Lüftung noch nicht erhalten. Speichern Sie das Energiemodell als JSON.".to_string());
    }
    Ok(())
}

/// 🏭️ Converts a native model""")
new=once(new,'    let text = write_records(&epjson_to_records(&document.value, DICTIONARY)?)?;','    require_idf_air_supported(&document.value)?;\n    let text = write_records(&epjson_to_records(&document.value, DICTIONARY)?)?;')
new=once(new,'    write_records(&epjson_to_records(&document, DICTIONARY)?)','    require_idf_air_supported(&document)?;\n    write_records(&epjson_to_records(&document, DICTIONARY)?)')
changes.append((idf,old,new))
patch=[]
for path,before,after in changes:
 assert len(str(path))<=256
 patch.extend(difflib.unified_diff([] if before is None else before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="/dev/null" if before is None else "a/"+str(path),tofile="b/"+str(path)))
(D/"central-air-export-live-draft.patch").write_text("".join(patch))
print("PASS detached current-source export overlay",len(changes),"owners")
