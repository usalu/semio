# Retained Renderer Package Reuse

The prepared renderer reuses an existing package only for an issued retained playground cut and a live prepared renderer proof. The canonical managed artifact reader retains the products store, publication and file digests while checking the source owner and package manifest. The renderer additionally requires the exact package name, four declared delivery files and the complete six-file publication roster. An absent package proceeds to build; a present invalid publication fails.

The publication marker records the owner and file names but no publication-time content digest. The reader hashes the current bytes and rechecks them while the lease is held; it cannot detect an earlier replacement whose contents and metadata remain acceptable. No historical digest baseline is asserted.

The neutral inventory fixture passed its Ajv validation and independent SQLite comparison. A second test confirmed forged invocation and cut objects are refused before the product is opened (2 tests, 13 assertions). A focused typecheck was requested and remained queued.
