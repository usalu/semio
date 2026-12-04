# Host Plumbing Test API Repair

The held generation 192 reported 34 host-plumbing lib-test errors. The browser-output tests used an obsolete caller constructor and snapshot acquire method, and did not import the current retained grant. The render-snapshot suite used the retired unaccounted publish and acquire methods. The native source fixture had separate hash and borrowing errors handled by another owner.

The browser-output suite now uses the existing paid original fixture caller and the current snapshot publication and read ports. The snapshot suite drives the current paid publication, output-loan and retirement paths; it retains the seed, revision, accepted state, supersession, and concurrent writer/reader cases. No runtime compatibility API was added.

The live host-plumbing test source boundary passed at 226,845 / 262,144 bytes, and both edited test paths resolve through `repo test-file --dry-run` to the host-plumbing library target. The repository Rust syntax check was queued behind machine capacity. Compilation and execution of these edited Rust tests have not yet been verified.

Review confirmed that the paid fixture caller is already exposed by the host test dependency, and the adapted test calls match the live caller, snapshot publication, output-loan and retirement signatures. This is static review, not a compile or execution result.
