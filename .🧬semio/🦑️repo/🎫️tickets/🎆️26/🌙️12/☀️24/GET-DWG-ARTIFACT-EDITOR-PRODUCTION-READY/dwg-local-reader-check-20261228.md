# Local DWG reader check without compiler admission

No Semio DWG native test binary was found in the prior descriptor target, source tree, or ticket inputs. No native compiler was started.

The already cached @mlightcad/libredwg-web 0.10.1 was loaded directly from the local Bun cache without installing packages. Run 20261228T043100515Z-86976-nkws6a read the checked-in AC1024 architectural asset and independently confirmed SHA-256 52d14a7bdb946099d3cf16fd276d19bd8924348fd02b2ddd0003cd4f6b34cce7, 48 model-space entities (22 LINE, 12 INSERT, 14 DIMENSION), and aggregate line length 7044. LibreDWG logged read code 4 while still returning the asserted data; this is not a clean status assertion.

This validates the sample against an independent WebAssembly reader. It is not Semio's native reader, does not exercise the held preview or proxy implementation, and is not release/browser proof. The synthetic BLOCK_HEADER fixture oracle and SQLite tests are recorded in the corresponding separate notes.
