# Stdio subset manifest duplicates

Five manifests had duplicate keys within their dependency tables. Removed only identical duplicate entries: CAD import dwg-read, CAD export dwg-write, BRep import and export dwg-snapshot, and image export pdf and svg. The grouped capability declarations remain; the image pdf and svg entries remain optional and the feature wiring is unchanged. No other dependency was removed.

Bun.TOML parsed all five repaired manifests and checked the retained declarations and image optional feature wiring; run 20261226T195803334Z-48477-fgtdlx. repo limits found six existing lockfile drift findings for BRep export: ruststep, semio-framework-diagnostic and serde_json missing from the lock entry, and semio-framework-3d-brep-representation, semio-framework-3d-brep-tessellation and semio-s-artifact-stdio-semio-mesh present only in the lock entry. The lockfile was not changed; capture's normal lock settlement must address this drift. No Rust build was launched.
