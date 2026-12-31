# Browser OBJ materials and drop routing

The bounded selected-file generator in `model-file/🔄️conversion/🖌️obj-materials.ts` resolves literal, NFC portable paths exclusively within its selected files, one OBJ and at most one declared MTL. It rejects duplicate or unreferenced paths, unsafe paths, undeclared/missing materials, unsupported appearance statements/options, over-limit sets and malformed numeric values; it retains exact image bytes. Kd is raw sRGB and opacity combines d or inverse Tr. Its progress follows the converter's logical-line continuation rules. Image identification currently checks PNG/JPEG signatures only; it does not claim that compressed image content is decodable.

The drop port recognizes the separately declared OBJ set capability, carries nested names, admits only otherwise unclaimed companions from that action, applies the tighter set limit before dispatch and maintains existing glTF selection semantics. The owner of another direct action is not stolen.

The language-neutral `obj-drop.cases.json` and existing `obj-companions.cases.json` drive persistent renderer tests; the existing fixture's Three OBJLoader and MTLLoader oracle independently confirms the geometry and material expectations used by the resolver tests. The new material and GLB tests are registered with the renderer suite.

Repo-managed Bun run 20261231T184905740Z-71045-6kuew4: 13 tests and 40 assertions passed, covering selected sets, nested folders, size refusal and owner identity, the existing glTF drop cases, graph refusals and progress. Isolated strict TypeScript check against a ModelFault declaration passed in 20261231T184455605Z-94186-1l3ogt. The repo test-file call for the persistent renderer tests was cancelled after waiting without a result; the Bun checks do not substitute for the full integration suite.

For image bounds, `📐️picture-limit/📄️header/🟦️.ts::statedPictureSizeV1` parses PNG/JPEG dimensions, and `readStatedPictureSizeV1` caps its JPEG header read. A consumer must impose its pixel and side budgets and separately validate browser decoding, rather than treating `oversizedPictureV1` returning undefined as proof of validity.
