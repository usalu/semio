# OBJ texture resize review

Read-only comparison, no native compile. The mesh-files writer, texture scaler, MeshFileWork, and generic job outcome worker are byte-identical in live and R, and each matches the fd50 source receipt under resume-ui/modules. Thus the examined OBJ/ZIP and scaler implementations do not differ across those sources. The fault encoder still emits generic job-session.terminal-fault.

Other job framework paths do differ from fd50/R: the outcome budget now publishes each origin with spent/work reset, session admission bounds an exhausted retirement-slot scan, and the protocol drive uses the current context clock. Their relationship to this export failure is unproven; no conclusion that they cause or fix it follows from this comparison.

Existing tests are separate: mesh-files/🖼️texture/🧪️tests/🦀️.rs scales an 8 × 4 PNG; mesh-files/🧪️tests/🔬️unit/🦀️.rs checks OBJ golden output and chunks an artificial JPEG; editor/🧪️tests/🔬️unit/🦀️.rs drives a whole stored-mesh export as STL and cloud exports. No test found drives a real resized texture into OBJ through the complete job.

The lowest pure chain test belongs in mesh-files/🧪️tests/🔬️unit/🦀️.rs: take a valid 2048 × 2048 PNG, run MeshTextureScaler to 1024, attach it to the existing UV mesh and finish an OBJ ZIP in small and large step budgets; independently unzip and decode the image, checking 1024 × 1024, ZIP integrity and geometry. The real sample is ✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples/🖼️assets/figure.glb; the previously exported original OBJ contains its 2048 × 2048 PNG. A deterministic language-neutral texture fixture plus independent ZIP/image reader avoids relying only on the writer as its own oracle.

Because the observed browser fault arose from the resumable job and the pure chain could pass, also extend the editor whole-job test using the real textured durable mesh, command {format: obj, unit: m, up: y, texture: 1024}, and actual segmented output; inspect both direct job refusal and independently parsed download. Compare the same fixture with GLB 1024 and original OBJ controls. Retain the actual actor/custody path for a browser regression.

## Added job regression

The editor whole-job test now reads the shipped figure GLB without copying it, extracts the actual geometry and 2048 × 2048 JPEG, converts it to the durable PNG representation, loads the document and dispatches OBJ/m/Y/1024. It checks the segmented download and optionally writes it to SEMIO_OBJ_RESIZE_DUMP. A ticket-owned fflate/sharp oracle checks ZIP members, OBJ/MTL references and 1024 × 1024 output. Independent glTF Transform confirmed the input has 7,601 vertices, 38,958 indices and a 2048 × 2048 image. The test exists in L and R, but has not been compiled or run; the external output oracle likewise awaits its dump.
