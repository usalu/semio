# WebKit static document writes

Pages baseline `20261230T024023456Z-96453-5j6wqd` used the installed D artifact and repeatedly received `500` on its Block 2D folder writes. Its compiled `/semio` folder path is served by the static site's local fetch routes, not by a missing server. The current Block site declaration instead selects `/@browser` and the browser document store; the actual declaration-to-builder test confirms both emitted settings.

A focused WebKit test against the live static route reproduced the error as `UnknownError: Error preparing Blob/File data to be stored in object store`. The route was persisting request `Blob` objects to IndexedDB. It now stores owned `Uint8Array` bytes for document archives, bootstrap staging and blobs. The same test passed afterward for document write/read, reserve/stage/publish and blob write/read. The separate current browser-folder path also passed in a WebKit page and dedicated worker. Strict TypeScript checking passed for the static route, and the existing recovery-route tests passed.

The installed D artifact was not changed. Its WebKit Pages result remains a failing baseline; a candidate built from the corrected sources still needs the full mounted Pages persistence replay.

Follow-up run `20261230T025046065Z-31748-6zeta4` passed in real WebKit and Chrome, in both page and dedicated worker. It verifies non-UTF8 bytes, response MIME and cache headers, hidden staged data before publication, and document and blob reads after same-origin reload.

The backbone route subsequently replaced whole-Blob admission with a streaming 256 MiB limit. It admits exactly the limit, cancels the body stream on the first overflowing chunk, returns 413 and opens no persistence transaction; stream read errors retain the ordinary failure route. Its geometrically grown buffer is capped by the authored limit. Neutral small-limit chunk cases agree with an independent SQLite byte-count check; run `20261230T033302347Z-82543-v7wtlk` passed seven focused and recovery tests, and strict TypeScript run `20261230T033308650Z-84432-84f5gt` passed. The browser matrix above predates this streaming change; no oversized browser allocation was run.

The separate static `semio-blob` PUT still buffers its complete request through `arrayBuffer()` and is subject to unbounded input buffering. The static route and the corresponding dev blob endpoint have no authored blob-size cap or 413 contract; replication's query count limits are not a byte-size policy for this endpoint. No quota was invented here.
