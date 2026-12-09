import os, re, sys
root = "✏️s/🔌️plugins/📕️norm/🗿️artifacts"
rows = [("en1990","high-consequence-office"),("en1992","liquid-retaining-fem-anchor"),("en1993","high-strength-connection"),("en1994","composite-bridge-girder"),("en1996","loadbearing-wall"),("en1995","glulam-footbridge"),("en1999","aluminium-roof-purlin"),("en1998","seismic-rc-frame")]
def find(parent, suffix):
    hits = [n for n in os.listdir(parent) if n.endswith(suffix) and (len(n) == len(suffix) or not n[-len(suffix)-1].isalnum())]
    assert len(hits) == 1, (parent, suffix, hits)
    return hits[0]
for k, ex in rows:
    art = find(root, k)
    base = f"{root}/{art}/{find(root + '/' + art, 'standards')}/" if False else None
    any_dir = f"{root}/{art}/🏅️standards/🔖️1/🪆️subsets/✳️any"
    exdir_name = find(f"{any_dir}/📚️examples", ex)
    exdir = f"{any_dir}/📚️examples/{exdir_name}"
    assets = f"{exdir}/🖼️assets"
    op = [n for n in os.listdir(assets) if n.endswith(".op.semio")]
    spr = [n for n in os.listdir(assets) if n.endswith(".spr.semio")]
    assert len(op) == 1 and len(spr) == 1, (assets, op, spr)
    snake = ex.replace("-", "_")
    test = f"{exdir}/🧪️tests/🧩️example/🦀️.rs"
    text = open(test).read()
    if "op_log_decodes_through_the_codec" in text:
        print("skip", k); continue
    block = f'''
/// 🔧️ The op log is a codec-shaped edit script: each line decodes through the artifact's own mutation codec, every id it names is a row of the example, and every edit is admitted and changes the example document.
#[test]
fn op_log_decodes_through_the_codec_and_applies_to_the_example() {{
    let text = include_str!("../../🖼️assets/{op[0]}");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("semio norm.{k}.op v1"));
    let edits: Vec<_> = lines
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| semio_s_artifact_norm_{k}_io::text::mutations::decode_{k}_mutation_json(line).unwrap_or_else(|error| panic!("{{line}}: {{error}}")))
        .collect();
    assert!(edits.len() >= 3, "the op log carries its edits");
    let base = semio_s_artifact_norm_{k}_io::text::snapshot::decode_{k}_dsl(crate::{snake}::PRIMARY_TEXT).expect("the DSL asset decodes");
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&base, edits);
    assert!(failures.is_empty(), "{{}} op breach(es): {{failures:#?}}", failures.len());
}}

/// 📡️ The snapshot asset is the pack print of the DSL document through the io codecs; with `SEMIO_UPDATE_GOLDEN=1` it is rewritten from the DSL first.
#[test]
fn snapshot_asset_is_the_pack_print_of_the_dsl_document() {{
    use semio_s_artifact_norm_{k}_io::binary::snapshot::{{decode_{k}_pack, encode_{k}_pack}};
    let document = semio_s_artifact_norm_{k}_io::text::snapshot::decode_{k}_dsl(crate::{snake}::PRIMARY_TEXT).expect("the DSL asset decodes");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../{exdir_name}/🖼️assets/{spr[0]}");
    if std::env::var_os("SEMIO_UPDATE_GOLDEN").is_some() {{
        std::fs::write(path, encode_{k}_pack(&document)).expect("write the snapshot asset");
    }}
    let bytes = std::fs::read(path).expect("read the snapshot asset");
    assert!(bytes.len() > 64, "the snapshot asset carries a real document");
    assert!(decode_{k}_pack(&bytes).expect("the snapshot asset decodes") == document);
    assert!(encode_{k}_pack(&document) == bytes, "the snapshot asset is the canonical print of its document");
}}
'''
    if not text.endswith("\n"): text += "\n"
    open(test, "w").write(text + block)
    print("appended", k, test.split("/")[-4])
