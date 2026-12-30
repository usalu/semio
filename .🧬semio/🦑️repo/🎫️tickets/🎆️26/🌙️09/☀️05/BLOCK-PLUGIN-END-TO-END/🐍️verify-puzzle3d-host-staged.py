"""🧪 Exercise Puzzle3D host-staged binding against the independent ZIP oracle."""
import os
from pathlib import Path

ticket = Path(__file__).parent
p = ticket / "🐍️verify-portable-catalog.py"
s = p.read_text()
anchor = '    let restored_by_puzzle = puzzle_reader::decode_catalog_bundle(&input);'
checks = r'''    let staged_url = format!("semio-blob:{}:1440388b", "a".repeat(64));
    let manifest = r#"{"schema":"manifest","objectKinds":[{"id":"one","coordinate":-0.0,"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}"#;
    let map = format!(r#"{{"1":"{staged_url}"}}"#);
    let staged = puzzle_reader::resolve_host_staged_catalog(manifest, &map).unwrap();
    assert_eq!(staged["objectKinds"][0]["representations"][1]["url"].as_str(), Some(staged_url.as_str()));
    assert!(staged.to_string().contains("-0.0"));
    for invalid in ["{}".to_owned(), format!(r#"{{"01":"{staged_url}"}}"#), format!(r#"{{"1":"{staged_url}","2":"{staged_url}"}}"#), format!(r#"{{"1":"{staged_url}","1":"{staged_url}"}}"#), r#"{"1":"semio-blob:bad"}"#.to_owned()] {
        assert!(puzzle_reader::resolve_host_staged_catalog(manifest, &invalid).is_err());
    }
    assert!(puzzle_reader::resolve_host_staged_catalog(&manifest.replace("semio-catalog:meshes/1.glb", &staged_url), "{}").is_err());
'''
assert anchor in s
s = s.replace(anchor, checks + anchor)
os.environ.setdefault("SEMIO_PORTABLE_RUST_BUILD", "/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build")
exec(compile(s, str(p), "exec"), {"__file__": str(p)})
