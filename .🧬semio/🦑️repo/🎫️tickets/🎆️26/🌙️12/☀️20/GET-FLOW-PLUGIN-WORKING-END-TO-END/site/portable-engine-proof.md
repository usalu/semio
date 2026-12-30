# Portable Flow engine proof

[Open the running proof](http://127.0.0.1:62091/proof/engines/) or serve the files from the [static build folder](../🗑️generated/flow-engine-poc-Sdqzca/) with an ordinary HTTP server. The folder starts at `index.html`. This engine demonstration covers the packaged Flow camera and snapshot, Graph selection and Editor text engines. The full Flow application, evaluation and extension runtime still require the managed component release.

The [packager](../engine-demo-poc.ts) copied the verified local engines and launcher from the existing demonstration. It checked the three actual Wasm module digests and changed four asset URLs and the HTML entry script to relative references. The artifact has nine static files plus a digest manifest. It has no build-time dependencies beyond the original verified local demo. The proof server deliberately serves only a nested URL and returns 404 for paths outside it.

Installed Chrome passed node selection, the Flow snapshot round-trip and Editor replacement with zero page errors. A separate Chrome run passed the English and German controls and the explicit language chooser. All nine served file digests and lengths matched the build, including the correct Wasm MIME types. These runs used the portable served folder. No files were staged to the Flow Pages repository.

- Packaged output `20261228T074202461Z-10250-ztodn1`.
- Engine behavior and language `20261228T074221291Z-11104-45c7e4` and `20261228T074221290Z-11105-gnwt7b`.
- HTTP file integrity `20261228T074251547Z-12828-z6qq6y` (35,820,840 bytes for the nine files).

The portable demo also passed Chrome mobile emulation at 360 × 800. Touch selected both nodes and applied the German text replacement. The page content fit its 360-pixel viewport with no page errors (`20261228T074507486Z-19695-xlfa12`).
