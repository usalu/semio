import json, os, re, shutil, sys
ROOT = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/"
SUB = "🏅️standards/🔖️1/🪆️subsets/✳️any/"
SPEC = {
 "⚡️din18599": ("din18599", "DIN V 18599", "🟫change-element-zone-id", ["wall-n", "roof", "zone-living"], "doc"),
 "🏭️vdi3805": ("vdi3805", "VDI 3805", "🚧️change-limits", ["VLV-50-001", "geom-valve-50"], "doc"),
 "⚖️en1990": ("en1990", "EN 1990", "🚦️change-reliability-member-id", ["G-sup", "Q", "beam"], "en1990"),
 "🏋️en1991": ("en1991", "EN 1991", "⚙️change-rotating-machine-eccentricity", ["office-l1", "roof-main", "facade-d"], "place"),
 "🏛️en1992": ("en1992", "EN 1992", "➖️remove-case", ["wall-W1", "anc-1"], "en1992"),
 "🔩️en1993": ("en1993", "EN 1993", "🧩️change-joint-plate-joint-id", ["member-b1", "joint-j1"], "place"),
 "🧩️en1994": ("en1994", "EN 1994", "➖️remove-case", ["beam-B1", "col-C1"], "place"),
 "🪵️en1995": ("en1995", "EN 1995", "➖️remove-panel", ["beam-B1", "conn-C1"], "place"),
 "🪨️en1996": ("en1996", "EN 1996", "🪚️change-chase-wall", ["wall-north", "chase-1"], "place"),
 "🌍️en1997": ("en1997", "EN 1997", "🏗️change-pile-group-pile-id", ["footing-F1", "pile-P1"], "place"),
 "🫨️en1998": ("en1998", "EN 1998", "✏️change-critical-region-building-id", ["bldg-office", "br-1"], "place"),
 "🪶️en1999": ("en1999", "EN 1999", "⭕️change-ring-shell-id", ["purlin-1", "shell-pass"], "place"),
}
VARIANT = {
 "doc": ("SceneInput { document: &document, report: &report, revision: SceneRevision { document_seq: 0, report_seq: 0 } }", "handles(&document, std::slice::from_ref(&drawn.entity))", "diagrams(&document, &report, Some(entity))"),
 "place": ("SceneInput { document: &document, report: &report, placements: &[], revision: SceneRevision { document_seq: 0, report_seq: 0 } }", "handles(&document, &[], std::slice::from_ref(&drawn.entity))", "diagrams(&document, &report, Some(entity))"),
 "en1990": ("SceneInput { document: &document, report: &report, placements: &[], revision: SceneRevision { document_seq: 0, report_seq: 0 }, combination: None, traffic_group: None }", "handles(&document, &[], std::slice::from_ref(&drawn.entity))", "diagrams(&document, &report, Some(entity), None)"),
 "en1992": ("SceneInput { document: &document, report: &report, placements: &[], revision: SceneRevision { document_seq: 0, report_seq: 0 } }", "handles(&input)", "diagrams(&document, &report, Some(entity))"),
}
RUST = '''//! 🎬️ {name} structural scene — the Rust SUBJECT adapter: the committed document is projected by the production `project`, and the named entity's kind, drag handles and focused diagrams are read off the production scene, handle and diagram functions. Step plumbing is the shared norm step layer.

use semio_repo_test_host::Adapter;

#[allow(dead_code)]
#[path = "../../../../../../../../../🔮️oracles/🥒️steps/🦀️.rs"]
mod steps;

#[cfg(feature = "sut")]
mod subject {{
    use super::steps::Binding;
    use semio_s_artifact_norm_{k}_inferences::evaluate;
    use semio_s_artifact_norm_{k}_io::text::snapshot::decode_{k}_snapshot_json;
    use semio_s_artifact_norm_{k}_scene::{{diagrams, handles, project, SceneInput}};
    use semio_s_plugin_norm_structural_scene::SceneRevision;

    pub fn binding() -> Binding {{
        let mut bound = Binding::none();
        bound.scene = Box::new(|context, fixture, entity| {{
            let text = String::from_utf8(context.input_bytes(fixture)?).map_err(|error| format!("{{fixture}}: {{error}}"))?;
            let document = decode_{k}_snapshot_json(&text).map_err(|error| format!("{{fixture}}: {{error}}"))?;
            let report = evaluate(&document);
            let input = {inp};
            let scene = project(&input);
            let drawn = scene.entities.iter().find(|candidate| candidate.entity.id == entity).ok_or_else(|| format!("the scene draws no entity {{entity}}"))?;
            let kind = format!("{{:?}}", drawn.entity.kind).to_lowercase();
            Ok((kind, {hd}.len(), {dg}.len()))
        }});
        bound
    }}
}}

/// 🧭️ Registration is by scenario family; this scene case has no reference implementation, so only the subject role exists.
pub fn adapter() -> Adapter {{
    #[allow(unused_mut)]
    let mut built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    {{
        built = steps::norm_adapter(subject::binding());
    }}
    built
}}
'''
def counts():
    p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "scene-counts.json")
    return json.load(open(p)) if os.path.exists(p) else {}
def run(only=None):
    known = counts()
    for dirn, (k, name, mut, ents, var) in SPEC.items():
        if only and k not in only: continue
        A = ROOT + dirn + "/" + SUB
        S = A + "🎬️scene/"
        C = S + "🧪️tests/🎬️scene-%s-1/" % k
        fx = S + "🧪️tests/🧫️fixtures/📄️documents/📍️default/"
        os.makedirs(fx, exist_ok=True)
        shutil.copy(A + "🧪️tests/🧫️fixtures/🧬️mutations/%s/✅apply/🔣️.before.json" % mut, fx + "🔣️.json")
        old = open(C + "🥒️.feature", encoding="utf8").read()
        body = old[old.index("Feature:"):].rstrip("\n")
        head, rest = body.split("\n", 1)
        rows = "\n".join("      | %s | %s | %s |" % (e, e, known.get("%s/%s" % (k, e), "solid|0|0").replace("|", " | ")) for e in ents)
        feature = ("@capability-%s-1-scene\n@no-oracle-%s-scene-projection-laws\n@comparison-ordered-json-v1\n" % (k, k) + head + "\n" + rest +
          "\n\n  The rows below are specification vectors of the production projection: each names one entity of the committed default document and the kind, drag handle count and diagram count its scene projection, handle set and focused diagrams must give. The remaining assertions above stay with the Rust unit tests of the scene crate.\n\n"
          "  @id-scene-law\n  @level-quick\n  @mode-conformance\n  Scenario Outline: the entity <entity> of the default document projects to its kind, handles and diagrams\n"
          "    Given the committed document shared://📄️documents/📍️default/🔣️.json\n    When the scene is projected\n    Then entity \"<entity>\" is of kind \"<kind>\" with <handles> handles and <diagrams> diagrams\n"
          "    Examples:\n      | id | entity | kind | handles | diagrams |\n" + rows + "\n")
        open(C + "🥒️.feature", "w", encoding="utf8").write(feature)
        inp, hd, dg = VARIANT[var]
        if var == "en1992": pass
        rs = RUST.format(name=name, k=k, inp=inp, hd=hd, dg=dg)
        open(C + "🦀️.rs", "w", encoding="utf8").write(rs)
        pk = [("semio-s-artifact-norm-%s-io" % k, A + "🚪️io/📦️packages/🦀️rust", "📥️ The scene case decodes the committed snapshot JSON with the io crate."),
              ("semio-s-artifact-norm-%s-inferences" % k, A + "🧬️schema/💡️inferences/📦️packages/🦀️rust", "⚖️ The scene projection reads the production check report."),
              ("semio-s-plugin-norm-structural-scene", "✏️s/🔌️plugins/📕️norm/🎬️structural-scene/📦️packages/🦀️rust", "🎬️ The scene revision stamp is a type of the structural scene crate.")]
        rel = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/" + dirn + "/" + SUB
        d = {"$schema": "../../../../../../../../../../../🧰️framework/🔨️modules/🧪️test/🧬️schema/🔣️.json", "schemaVersion": 2,
             "_comment": "🧩️ The scene owner's own contribution: the recorded no-oracle decision of its scene projection laws and the packages its generated Rust subject host links.",
             "oracles": [],
             "noOracleDecisions": [{"id": "%s-scene-projection-laws" % k, "capabilities": ["%s-1-scene" % k], "rationale": "The scene model, its entity kinds, drag handles and focused diagrams are this repository's own vocabulary; no third-party library projects a %s snapshot. The crate's own unit tests verify the diagram numbers against independent oracles; the per-entity kind, handle count and diagram count are specification vectors written from the entity model." % name, "substitutes": ["specification-vectors"], "coversMutations": False}],
             "subjectHostPackages": [{"implementation": "rust", "package": n, "path": p if p.startswith("✏️s") else rel + p.split(SUB)[1], "rationale": r} for n, p, r in pk]}
        if var == "en1992": pass
        os.makedirs(S + "🔮️oracles", exist_ok=True)
        json.dump(d, open(S + "🔮️oracles/🔣️.json", "w"), ensure_ascii=False, indent=2); open(S + "🔮️oracles/🔣️.json", "a").write("\n")
run(sys.argv[1:] or None)
