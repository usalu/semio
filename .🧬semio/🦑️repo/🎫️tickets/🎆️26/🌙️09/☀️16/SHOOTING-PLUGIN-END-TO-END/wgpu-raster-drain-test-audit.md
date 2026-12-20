# WGPU raster drain test child audit

The file 🧊️renderer/🧾️frame-build/🧮️frame-transaction/🧪️raster-drain-resume.rs is absent locally. Typed fleet read of that exact path on g1-m02 and g1-m10 returned error missing and zero bytes, so neither peer supplies exact authored source.

The parent 🦀️.rs:4-6 declares the child under cfg(test). 🧾️frame-transaction/🦀️.rs:33 includes that parent in package semio-renderer-wgpu-frame-transaction. Compiling that package as a library unit-test harness, including a workspace test selecting it, requires the child and fails while missing. Ordinary WGPU dependency compilation does not set cfg(test) for dependencies and does not require this child merely because the package is linked. The source distinguishes RasterDrainResume::Build and Finish and routes them at lines 421, 726 and 771-791, but that does not establish exact missing test content. No source was edited and no build was run.
