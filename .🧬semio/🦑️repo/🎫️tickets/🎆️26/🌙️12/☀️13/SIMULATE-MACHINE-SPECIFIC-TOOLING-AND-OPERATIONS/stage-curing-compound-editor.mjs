import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix = globalThis.curingCompoundPrefix ?? new Map();
const edits = [];
const once = (source,anchor,next) => {
    assert(anchor);
    assert.equal(source.split(anchor).length,2,anchor);
    return source.replace(anchor,() => next);
};
async function edit(file,rewrite) {
    const path = root + file;
    const before = await (prefix.get(path) ?? readDisk(path,"utf8"));
    edits.push([path,before,rewrite(before)]);
}

const textEn = "Select fresh concrete, confirm the ready surface and choose a spray path that fits.";
const textDe = "Frischbeton wählen, die bereite Oberfläche bestätigen und eine passende Sprühbahn wählen.";
const kind = "CuringCompoundSpray";
const measure = "ProcessMeasure::" + kind + " { .. }";
const recipe = "MeasureRecipe::" + kind + " { .. }";
await edit("🎮️commands/🪜️step/🦀️.rs", source => {
    const start = "/// ⚙️ Commits a certified steel parting after the virtual clamp is explicitly confirmed.";
    const finish = "/// 🔩️ Commits a certified piloted counterbore with an explicitly authored fixture.";
    const begin = source.indexOf(start);
    const end = source.indexOf(finish,begin);
    assert(begin >= 0 && end > begin);
    let cloned = source.slice(begin,end)
        .replace(start,"/// 🌫️ Deposits the metered membrane after the ready fresh surface is declared.")
        .replace("/// ⚙️ Arms a grinder only after the user confirms the displayed virtual clamp setup.",
            "/// 🧴️ Arms the nozzle only after the user confirms the selected surface is ready.")
        .replaceAll("AngleGrinderParting",kind)
        .replaceAll("angle_grinder_parting","curing_compound_spray")
        .replaceAll("angle-grinder-parting","curing-compound-spray")
        .replaceAll("clamp_confirmed","surface_ready")
        .replaceAll("process3d.grinder.invalid","process3d.curing-compound.invalid")
        .replaceAll("angle_grinder_placement_at","curing_compound_placement_at")
        .replaceAll("angle_grinder_rule_context","curing_compound_rule_context")
        .replace("Stahl, virtuelle Spannung und Trennweg prüfen.",textDe)
        .replace("Check steel, virtual clamp and cutting path.",textEn);
    const bare = "let measure=measure_for_capability(capability,None);";
    cloned = once(cloned,bare,"let mut measure=measure_for_capability(capability,None);" +
        "let ProcessMeasure::CuringCompoundSpray {surface_ready,..}=&mut measure else{return Err(invalid())};*surface_ready=p.surface_ready;");
    source = once(source,finish,cloned+finish);
    const nativeGeneric = source.split("\n").find(line => line.includes('"process3d.grinder.clamp-required"'));
    source = once(source,nativeGeneric,nativeGeneric +
        '\n        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::' + recipe +
        ') {return Err(Fault::new(semio_plugin::FaultOrigin::App,FaultCode::new("process3d.curing-compound.invalid"),' +
        'if ctx.labels().is_de(){' + JSON.stringify(textDe) + '}else{' + JSON.stringify(textEn) + '}.into()));}');
    const pose = " | ProcessMeasure::AngleGrinderParting { .. }";
    source = once(source,pose," | " + measure + pose);
    const clipboard = source.split("\n").find(line => line.includes("Grinder cuts require the selected clamp setup"));
    return once(source,clipboard,clipboard + '\n        if copied.iter().any(|step| matches!(step.measure,' + measure +
        ')) {return Err(ClipboardError::ParseFailed("Curing compound requires a new ready surface and spray path".into()));}');
});
await edit("🦀️.rs", source => {
    const call = "add_angle_grinder_parting, arm_angle_grinder_parting,";
    source = once(source,call,call + " add_curing_compound_spray, arm_curing_compound_spray,");
    const line = source.split("\n").find(value => value.includes('"armAngleGrinderParting"'));
    const direct = source.split("\n").find(value => value.includes('"addAngleGrinderParting"'));
    assert(line && direct);
    const newLine = value => value.replaceAll("AngleGrinderParting",kind).replaceAll("angle_grinder_parting","curing_compound_spray").replaceAll("angle-grinder-parting","curing-compound-spray");
    source = once(source,line,line + "\n" + newLine(line));
    return once(source,direct,direct + "\n" + newLine(direct));
});
await edit("🪟️editor-impl/🦀️.rs", source => {
    for (const action of ["addAngleGrinderParting", "armAngleGrinderParting"]) {
        const line = source.split("\n").find(value => value.trimStart().startsWith('"' + action + '" => Ok('));
        const cloned = line.replaceAll("AngleGrinderParting",kind).replaceAll("angle_grinder_parting","curing_compound_spray")
            .replaceAll("clamp_confirmed","surface_ready").replaceAll("clampConfirmed","surfaceReady")
            .replaceAll("requires clamp confirmation","requires a ready surface observation");
        source = once(source,line,line + "\n" + cloned);
    }
    return source;
});
await edit("🧰️kit/🦀️.rs", source => {
    const anchor = '            ("process3d.forstner-bore.invalid",';
    return once(source,anchor,'            ("process3d.curing-compound.invalid", LocalizedLabel::native(' +
        JSON.stringify(textEn) + ', ' + JSON.stringify(textDe) + ')),\n' + anchor);
});
await edit("📌️panels/🛍️catalogue/🦀️.rs", source => {
    const anchor = source.split("\n").find(line => line.includes("let grinder = matches!"));
    source = once(source,anchor,anchor + "\n    let spray = matches!(&capability.recipe," + recipe + ");");
    source = once(source,"let geometry_checked = ","let geometry_checked = spray || ");
    const summary = source.split("\n").find(line => line.trimStart().startsWith("if grinder { summary"));
    return once(source,summary,summary +
        "\n    if spray { summary = format!(\"{} · {summary}\", if labels.is_de() {" + JSON.stringify(textDe) + "} else {" + JSON.stringify(textEn) + "}); }");
});
await edit("🎮️commands/🌍️world/🦀️.rs", source => {
    const grinder = source.split("\n").find(line => line.includes("AngleGrinderParting") && line.includes("return None"));
    return once(source,grinder,grinder + "\n            if matches!(step.measure, " + measure + ") { return None; }");
});

for (const [path,,value] of edits) {
    const fmt = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {
        stdin: Buffer.from(value), stdout: "ignore", stderr: "pipe",
    });
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
export const plannedEdits = edits;
console.log("Curing compound editor direct and arm commands staged with explicit ready-surface observation.");
