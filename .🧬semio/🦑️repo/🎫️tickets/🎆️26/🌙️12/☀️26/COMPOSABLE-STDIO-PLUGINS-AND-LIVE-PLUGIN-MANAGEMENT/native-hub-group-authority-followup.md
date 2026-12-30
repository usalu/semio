# Native Hub group authority follow-up

The existing trusted-catalog loader verifies the native component's SHA-256 and BLAKE3, the canonical descriptor, dependencies, and a release receipt before constructing a process-lifetime verified catalog. Its retained assets can reverify bytes when streamed. The catalogue is a useful source of native artifacts, not itself a client grant.

The existing GET /trusted-catalog/plugin-modules is explicitly public in hub bootstrap assets. It advertises browser bundle identity alongside the native component, descriptor and receipt digests. It is not authenticated group admission. Its generation_id is documented and computed as the identity of the sorted document-open projection; this is not a commitment to all packages in the advertised roster. The scoped browser proxy is a local route restriction, not a Hub authorization grant. Do not treat either as native receipt authority.

The document-open authority authenticates a session or share against a specific DocumentScope, checks and revalidates it, binds exact package and catalog generation, and holds a current-catalog fence. Its execution-target lease is explicitly document/surface-scoped. It cannot grant an independent native group selection.

A native flow needs a distinct schema and authenticated scope (likely a session with a space membership), an immutable roster commitment covering every selected package identity, version, native component digest, descriptor digest, receipt digest, dependencies and tags, and current-generation fencing and membership revalidation at issuance and retrieval. The Hub must serve exactly the native component, canonical descriptor and receipt retained by that same verified generation. The client must validate the exact authority and all acquired bytes before Store admission, reject missing dependencies and generation changes, and surface progress and cancellation. The native Store's file-only installer remains separate. These are prerequisites for a real end-to-end change; a browser index projection or partial stub would make an unsupported security claim.

Verification: source inspection of hub bootstrap assets, access-grants, trusted-catalog contract, verified-catalog, loader and plugin-module laws, and framework scoped-proxy schema. No product files changed and no tests run. Repository show projects failed because the sealed graph partition is missing; repo tools exec cat waited on critical host memory and was cancelled. Blocker g1-m11-946 reports this infrastructure condition.

## Implemented native roster retrieval slice

Added schema-first native roster and space response contracts, a neutral fixture with independently reproduced SHA-256 identity, a private native projection over verified packages, and GET /spaces/{space_id}/native-roster. The response requires a session with active space membership and holds the existing binding gates and current-catalog read lease until response construction. Its identity covers sorted package identities, component, descriptor and canonical receipt digests, dependencies, and tags. It is not an acquisition or installation grant. Responses are no-store and limited to 4 MiB.

Verification: repo tools exec --light bun -- test ./🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/📇️native-roster/🧪️tests/🟦️.test.ts passed (1 test, 7 assertions); Ajv validates both schemas and Node's SHA-256 independently reproduces the fixture. Rust unit and HTTP laws were added but not run. Even repo tools exec --light rustfmt --check waited on machine capacity behind 34 jobs and was cancelled. No Rust build or route execution has been verified.

## Exact native artifact delivery

Added schema-first GET /spaces/{space_id}/native-roster/{roster_identity}/packages/{plugin_id}/{asset}, for component, descriptor and canonical receipt only. Each request requires a current member session, the exact current roster identity and a verified package. Small resident assets are selected under the membership and catalog fences. Component streaming uses the established stream limiter and hash-verifying retained asset stream, reacquiring the membership and exact catalog-owner fences for each chunk so a slow client cannot hold revocation or publication indefinitely; stale or revoked transfers terminate. Content is application/octet-stream with length and no-store. This grants retrieval only; native installation remains separate.

Verification: the roster and request Ajv tests pass via repo tools exec --light bun (2 tests, 11 assertions). The HTTP law now checks denied credentials, stale roster, missing package and the exact SHA-256 of all three served artifacts. Rust and HTTP execution remain unverified due host capacity; no duplicate compiler build was started.

## Native roster staging adapter

Added a purpose-specific ProgramBridge adapter that requires the exact authenticated roster and acquired package row, checks scope and identity, canonical release receipt, byte digests, component length, and descriptor version, dependencies and tags, then returns an entry through the existing canonical Pack validator. It uses no document execution-target lease. The shared execution-target store now stages component and descriptor by verified content address and reuses an already valid file, with concurrent publication checks. The adapter reports verification, staging, loading and ready and observes cancellation between stages.

Verification: repo tools exec --light bun -- test ./🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🔌️client/🧩️execution-target-module/🧪️tests/🟦️.test.ts passed (2 tests, 11 assertions): independent Node SHA-256, SQLite fixture and source checks. A Rust staging law is authored but unrun; no compiler build was started. The existing store uses synchronous hash and write operations, so cancellation is not observed inside a large store operation and progress is at stage granularity.

## Responsive native staging

Replaced the roster-only synchronous exact-file store path with 64 KiB incremental hashing, cache verification and staged writes. Each chunk yields, checks cancellation and reports byte progress. Temporary stage files have drop cleanup; both artifacts are staged before publication, and cancellation is checked before each rename. Existing document execution-target resolution was not changed. The two content-addressed cache renames are independent: cancellation or an error between them can leave one valid cache object, never a partial file or admitted ProgramBridge entry.

Verification: the Bun/Node SHA-256, SQLite vector and source checks pass (3 tests, 15 assertions). The fixture covers cancellation during verification, during writing and after the final write before publication. A Rust law consumes those vectors and asserts cancellation, no published object and no stage residue, but has not run because compiler admission remains under pressure.

## Native Hub group dependency planning

Added a private native-only plugin-action child planner over the verified native roster. It deduplicates/sorts selected roots, evaluates each root independently with the existing dependency-first graph routine, refuses missing or cyclic graphs, nonmatching exact version pins, foreign/suppressed owners, corrupt rosters and duplicate resident rows, and requires exact same-scope resident row equality unless an explicitly selected resident is reloaded. It returns qualified roots, unique dependency-first closure and staging subset, and refused roots. It does not publish or mutate Shell state.

Verification: repo tools exec --light bun -- test the native-hub-group SQLite fixture test passed (10 portable graph cases). A Rust law consumes the same fixture and adds corrupt roster and duplicate resident cases; Rust tests remain unrun under host capacity pressure.
