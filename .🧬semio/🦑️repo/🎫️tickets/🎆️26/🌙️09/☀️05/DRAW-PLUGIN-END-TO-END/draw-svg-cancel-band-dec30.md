# Draw SVG cancellation acceptance

The opt-in SVG cancellation probe now reads the shell's mounted document-export row. It follows the cancel button's accessibility description to the status label and reads the native progress element linked to that label. It ignores hidden rows and file-intake progress. The probe requires a blank drawing, watches for a new unique row with advancing status or progress, cancels that exact row, checks that it retires without downloading, and verifies a subsequent edit.

The probe requires the Pages release version, manifest SHA-256, and Draw component SHA-256. It checks the release and component before launch and after cancellation. Mounted navigation also verifies the browser's entry bytes. The browser test is opt-in and awaits a production candidate.

The DOM contract fixture and seven adjacent Pages pin tests passed in `20261230T160444914Z-74989-vg28bb`. The probe passed Node syntax checking in `20261230T160329201Z-52989-v3sk07` and refused a version-only invocation before browser launch in `20261230T160346350Z-58338-uw7u75`.

The managed Rust scene test reached the Cargo lane allocator and still awaits room for its lane. The allocator reported about 22 GiB free with an estimated 8 GiB committed to writes in existing lanes. The repository cleaner is running with its active-work and retained-artifact protections. A process census found two existing defunct processes, which are already exited, and identified no Draw-owned zombie consuming the missing memory.
