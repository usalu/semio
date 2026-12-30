"""🧪 Exercise Puzzle5D staged binding with the independent portable ZIP oracle."""
from pathlib import Path
p = Path(__file__).with_name("🐍️verify-puzzle5d-bundle-reader.py")
s = p.read_text()
s = s.replace("helper = (ticket /", "standins += \"\\nextern crate self as semio_os_kernel; pub use semio_framework_replication_mutation::StoredReference;\\n\"\nhelper = (ticket /", 1)
s = s.replace("    let decoded = prepare_block5d_geometry_bundle(&block5d).unwrap();", """    let view = bundle::CatalogBundle::decode(&block5d, codec::MAX_BYTES).unwrap();
    let url = format!(\"semio-blob:{}:1440388b\", \"a\".repeat(64));
    let assets = format!(r#\"{{\"1\":\"{url}\"}}\"#);
    let staged = prepare_staged_block5d_geometry_catalog(view.catalog, &assets).unwrap();
    assert_eq!(staged.parts[0].representations[1].url, url);
    assert!(prepare_staged_block5d_geometry_catalog(view.catalog, \"{}\").is_err());
    assert!(prepare_staged_block5d_geometry_catalog(view.catalog, r#\"{\"1\":\"invalid\"}\"#).is_err());
    let decoded = prepare_block5d_geometry_bundle(&block5d).unwrap();""", 1)
exec(compile(s, str(p), "exec"), {"__file__": str(p)})
