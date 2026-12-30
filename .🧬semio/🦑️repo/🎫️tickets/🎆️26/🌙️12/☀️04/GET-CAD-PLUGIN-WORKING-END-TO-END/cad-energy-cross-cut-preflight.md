# Energy cross-cut preflight

The retained Energy Cargo unit graph at `/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs/wLbNYlX/l/unit-graph-release-17-lean.json` contains 755 units and 513 distinct local package directories. Its local package IDs point into strict cut `2c8b3eb6bde3`.

The owner snapshot row digest comparison against `109139e751fe` found zero changed rows beneath those 513 package directories. The Energy workspace Cargo.lock SHA-256 prefix is `15eeab00d7c81541` in both cuts. This is a package-directory preflight and does not establish closure equality for shared inputs outside those directories, build scripts referencing outside files, or the published model receipt. Run the existing `verify-cad-published-model.ts` against the new cut after the owner publishes the component.
