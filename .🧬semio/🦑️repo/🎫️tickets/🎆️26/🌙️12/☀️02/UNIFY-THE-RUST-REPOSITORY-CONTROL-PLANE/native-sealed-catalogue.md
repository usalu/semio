# Native Sealed Build Catalogue Reads

The current-generation `repo show projects` and `repo show targets` path uses the existing graph cache's shared reader to obtain the exact immutable manifest bytes. The Rust worker independently verifies the manifest digest, generation and identity against the admitted witness, validates the closed manifest schema, and projects sorted unique names and withheld notices. UTF-16 ordering agrees with the existing CLI. The caller still owns bilingual stale-generation and withheld notices, output files, request cancellation, lease lifetime, and the same missing-generation diagnostics.

The publication path records bounded withheld notices in the authenticated manifest. It derives them from the same global and unavailable-owner fragments used by the existing graph assembly, then stores them under the manifest's content digest. Readers verify the named source fragments still exist and that their compressed bytes match the original hashes. Current queries can take this path without expanding projects or inflating those fragments. An older manifest without the optional projection or one that exceeds the finite worker bound uses the established catalogue reader. Metadata refresh, closure repair, compare-and-swap merge, and a fresh publisher return the exact manifest that was published. Existing pinned reads, file outputs, selected scopes, and fresh graph options remain under the same policy.

## Verification

- Four projection tests passed with 30 assertions against independent Ajv, Node SHA-256, JavaScript UTF-16 sorting, and streaming JSON. Altered digests, identities, generation numbers and notice shapes were rejected without result bytes.
- Ten current-generation tests passed with 181 assertions, including Python oracle project parity, exact original witness bytes, established manifests without the projection, corruption, and both languages.
- The 37-case generation-engine suite passed 8,698 assertions, including fresh publication, torn and retired reads, repair and compare-and-swap merge.
- The admitted public Rust executable built successfully. Its process fixture published a new three-owner generation in the production graph cache, ran `repo graph`, `repo show projects`, `repo show targets`, `repo show project` and single-project file output, and compared their output with the direct TypeScript store reader. The process passed all 27 assertions in 26.23 seconds after admission, including exact plain-text output and localized age and withheld diagnostics in English and German. The profile confirmed the Rust digest-verified manifest projection for both catalogue reads. [Public process fixture](verify-public-catalogue.ts)

The public command still obtains its graph cache authority through the build door. The direct Rust frontend does not open a detached cache pathname. Whole-graph JSON formatting already streams through Rust, while graph generation, platform cache ownership, and decompression and expansion of whole-owner fragments remain with the designated cache owner.

## Explicit public checkout

On 3 December the admitted public fixture passed all 32 assertions in 30.05 seconds. The failure on the previous run came from the child inheriting its parent's checkout while the graph had been published in an isolated checkout. Every public subprocess now passes its checkout using the standard `--repo` option. The test exercises fresh publication, current reads, withheld notices in two languages, file output, verified worker routing and refusal of a missing closure.
