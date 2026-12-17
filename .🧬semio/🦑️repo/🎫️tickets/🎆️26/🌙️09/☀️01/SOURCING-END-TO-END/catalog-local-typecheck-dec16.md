# Scoped Catalog Typecheck

The repository-owned local typecheck checked the three changed catalog sources for package selection, materialized publication and source closure without importers. Run `20261216T185513113Z-53125-mgeazm` exited 0 with no scoped errors, diagnostic records or declaration drift. It counted 20 diagnostics elsewhere. Three generated declaration targets were not refreshed in this run.

The complete operation took 206.087 seconds. The checker reported 172.83 seconds. Its consistent source capture covered 190,056 files and copied 45 changed entries in two passes over 19.66 seconds. The source cut was `d4b3fcd40b6f`; the build continued in the same workspace on its separate previously captured Rust cut. The official command reported the same macOS shared-volume consent condition and skipped shared fleet inputs. No consent was requested.

The next development-speed improvement is to typecheck an exact dependency closure from an admitted source snapshot and cache the declaration prerequisites against their input digests. Measure captured file count and elapsed time, generated declaration time, direct target diagnostic time and importers separately. The three-file baseline provides a before measurement without relying on general estimates.
