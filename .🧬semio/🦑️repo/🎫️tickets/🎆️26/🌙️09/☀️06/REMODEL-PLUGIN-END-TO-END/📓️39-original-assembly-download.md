# Original instanced assembly download

The live Export panel has a separate, localized original-example row. It explicitly says the file is not current edits. It invokes the existing exportModel host-only route with a dedicated format, returning the bundled original GLB by DownloadMediaExport. The regular document export path is unchanged. The source download does not inspect or mutate the current snapshot; it is not editable-instance persistence inside Remodel.

The authored 6,636-byte GLB is built from the committed component solids and placement fixture. The independent Ajv and glTF Transform oracle regenerates the exact bundled bytes, reads 13 mesh-bearing named nodes referencing four shared meshes, and checks Y-up bounds. The neutral command fixture and Rust unit exercise the source download against different document IDs and assert no document mutation; they are authored but not compiled. Browser journey 🧪️original-assembly-download.mjs checks a source download on two different documents and the shared geometry. Against installed candidate 37 the row was absent as expected; a candidate including this change is needed for positive browser verification.

The checked-anchor, idempotent selective staging script is 🧪️stage-original-source.mjs. Its default is read-only validation and --apply stages the named files. It has not been run against the pinned tree while candidate 38 compiles. No common shell or dependency was changed.

The staging dry run initially found that the pinned picker fixture lacked the assembly row. The script now inserts the exact live row if missing and checks existing rows for conflicts; a read-only dry run subsequently validated all ten files. No pinned file was written.

The release pin now includes the original instanced download, the separately controllable Viewer layers, and the shorter next-run camera position title in English and German. The English download label is “Two-dwelling example · original instanced GLB”. The native component linked successfully with these changes. Before that build I reclaimed two cache entries by their older timestamps. The next Cargo run identified them as required for this pin and rebuilt the dependent units. Subsequent packaging keeps the active Cargo target intact.

The browser fixture compares the downloaded bytes with the authored source and uses glTF Transform to verify the four mesh reuse counts of two, two, three and six. It exercises the default document and the authored window document. It also checks the media filename. The packaged component passed the download journey.

The candidate returned a 6,636-byte GLB from both documents. Both files matched the bundled source byte for byte. glTF Transform confirmed 13 placements using four shared meshes. Chromium recorded zero browser errors.

The same candidate reopened the saved reconstruction in Chromium. Editor displayed eight image planes, retained the selection while editing and undoing a camera coordinate, and displayed the next-run label in full. Viewer independently passed the four camera and photo visibility combinations after replay. The journeys took 25.43 and 34.89 seconds, respectively, and reported zero browser errors.

The candidate inventory contains 1,207 files and 109,069,683 bytes with zero findings. Core SHA-256 is `bfbda2adc98074db3eb5c2720186336010e5ab74fa6a1515e5a974ea70ea5ded`. The asset difference from the installed candidate 38 is limited to the Remodel component, the regenerated worker and the packed manifest. The dense offload kernel kept its exact hash. All four localized camera and download titles are present in the compiled core.

Candidate 39 is installed at `/Users/ueli/Documents/remodel.semio-tech.com`. It changed ten build-owned files, and the installer reverified all 1,206. The independent installed audit found zero issues across 1,208 files. The custom domain and README kept their prior checksums. The checkout has the staged public build for the user's commit and push.

The installed Chromium journey again downloaded the exact original from each document. The installed Viewer completed the four visibility combinations in 38.38 seconds. Managed WebKit reopened the reconstruction, displayed eight image planes, hid the selected plane from its camera view, and edited and undid its camera position in 23.38 seconds. Firefox 162.0.2 passed startup. The interaction reports recorded no browser errors.
