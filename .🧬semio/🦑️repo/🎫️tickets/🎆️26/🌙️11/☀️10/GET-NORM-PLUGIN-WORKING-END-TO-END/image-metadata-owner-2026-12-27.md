# Image metadata owner — 2026-12-27

The raster module mounts the missing 🧼️metadata/🦀️.rs and reexports its six image metadata removal symbols. The file was absent live and from cuts 401c8b73f7b7 and e03366e3b875; authorized reads from g1-m14 and g1-m18 also returned missing (runs 20261227T041638195Z-45932-iv15fn and 20261227T041638195Z-45933-1mckra). No authentic source or digest was recovered.

A Rust-source scan of Framework modules and s found the reexports through pixels codecs and facade, plus a Draw import-image admission unit test comparing resulting asset bytes with semio_framework_pixels::remove_image_metadata. The intended removal behavior therefore has a concrete downstream test. No files outside this note were changed and no build was run.
