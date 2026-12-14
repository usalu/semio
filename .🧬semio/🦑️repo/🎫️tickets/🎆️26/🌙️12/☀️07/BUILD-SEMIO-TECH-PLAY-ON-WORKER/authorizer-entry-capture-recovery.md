# Authorizer entry capture recovery

Promotion `20261213T191844166Z-57092-4weiuc` could not load `requireNxAuthorizerEntrySitesDeclaredV1`. Its live peer promoter also requires `requireNxAuthorizerWorkerRolesDispatchedV1`. Both were absent from the live authorizer owner, SHA-256 `27b8b5337d23d898b81c947be3956ee34daa87dcd1715a8785d4d5784eec159d`.

Coordinator segment 1465 publishes successor `14d6951e77f1cc9a52fbd9c135dee0b758ffb857853cb9c0770932e7e52ad458` against that exact base. The blob hash was verified, and its coherent feature diff adds the two guards, literal process/thread entry capture and the sealed-entry exclusion. The existing computed-entry schema and scanner exports were present. The live base was reread and checked immediately before applying those exact authored changes; the resulting file has the published successor hash.

The existing entry-closure test failed at import before repair in `20261213T191940456Z-58177-82tj2x`. Both entry-closure and worker-role suites passed six tests and 14 assertions in `20261213T192004530Z-58679-hugs0l`. A direct import of the actual promoter and both guards passed in `20261213T192017200Z-58907-zwpsjo`. A prior probe used a guessed promoter export name and failed for that test error; the corrected probe imported its namespace. No promotion, cache mutation or process signal was issued.
