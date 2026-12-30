# Fleet store-read policy recovery

The NodeGraph retry 20261227T035655256Z-1597-4i014a stopped before Cargo because the store-read TypeScript importer could not resolve its adjacent JSON. Signed fleet read from g1-m14, run 20261227T035730946Z-2754-wx3xvo, returned a 2,346-byte importer with SHA-256 a7f9009c252bc981bf6029e49cab407f8195d808bb79ba242b80a10fcae8d517, matching the current local importer, and its 60-byte JSON with SHA-256 03f7ca2e4556118535af3bd30efd62e627fe59639ac21e41a1bc4e69ca93020e. g1-m21 had neither file.

After independently checking both SHA-256 values, run 20261227T035748209Z-3277-modc1t restored only the JSON through exclusive creation. Its values are deadlineMilliseconds 1500 and closedMilliseconds 60000. Direct live TypeScript import and an independent Ajv closed-object schema/positive-integer check passed in 20261227T035811030Z-4074-r9zpwu. The importer references an adjacent tests directory that is absent locally, so this is not a pass of that missing suite. No native build was started.

The fleet read also reported an independently missing packed CAS reader and used the stored build-tool generation; this was not edited in this recovery.
