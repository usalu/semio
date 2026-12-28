# Workshop contribution payload measured from Pages

The existing Pages checkout was clean in `20261227T050752912Z-4103-vax5t3`. The retained measurement script decodes the deployed Process and four Workshop extension descriptors with the repository Pack reader. It invokes the production contribution-scoping function for the `process.machines` topic and encodes a representative `setContributions` invocation for the deployed editor ID. This is a measurement of existing site inputs and current pure encoding functions. A fresh mounted release remains unavailable.

| Measure | Result |
| --- | ---: |
| Descriptors | 5 |
| Contributions in the complete topic | 91 |
| Scoped UTF-8 catalog | 2,045,437 bytes |
| JSON invocation | 2,597,298 bytes |
| Pack invocation | 2,045,618 bytes |
| Gzip over the catalog | 239,859 bytes |
| Brotli quality 6 over the catalog | 176,210 bytes |

The four aggregate entries are 156,927 to 310,643 bytes each. Each contains one material's `machinesJson`, with 21 concrete, 24 metal, 19 robotic, and 22 wood machine records. The remaining extension entries include separately authored `toolsJson` on the same topic. The measurement preserves both kinds. The existing command allows 49,152 raw bytes, so it cannot carry the whole catalog, any of the four individual machine aggregates, or the complete compressed catalog even before wrapping. The current generic decoder's public command body limit is 262,144 bytes. Its larger paging assembly allowance does not lift that decoder limit.

The exact run was `20261227T051307685Z-15124-iz0j2d`; the per-descriptor shape inspection was `20261227T051409090Z-16765-hhw70r`. These results support a receiver-owned bulk source with a separate bounded reservation and one configuration publication. A usable transfer must retain large grouped machine records, separately authored tool entries, and all metadata. Padding the command limit to cover this one catalog would leave the ownership, cancellation and commit-acknowledgement requirements unresolved.

The current canonical Pages target run `20261227T051431782Z-18106-tbtv4t` reproduced the live capacity format refusal and the missing task kernel in the sealed fallback before producing a release artifact.


## Structured input extent

The existing first-party Pack reader and contribution scoper were rerun against the unchanged Pages checkout. The retained measurement script now checks the full roster and the Process structured output limits. Run 20261227T072638060Z-15725-ay1deg passed: 91 records contain 2,094 JSON values and object keys at maximum container depth 5, with a 2,045,437-byte serialized input. The actual predicate selects five singleton-array units totaling 916,788 bytes; their sizes are 3,403, 156,929, 239,791, 310,645 and 206,020 bytes. The base Process unit has moduleId geometry and a 2,761-byte machinesJson. All 86 unselected records have the keys appId, iconId, label, moduleId and toolsJson. Every selected payload also passed the source's field, localization and per-string size checks. The measured result fits the declared 32-depth, 65,536-item, 8 MiB input, per-unit and aggregate limits. This independently measures the source data; it does not execute the Rust producer or prove its custody accounting.

The full-input writer now observes each newly entered borrowed JSON frontier, counts its value and object keys, and checks container depth without another scan or input copy. Native tests for an over-deep unselected payload and item overflow are authored but have not run. The independent Ajv depth oracle and JSON counter accepted the synthetic 91-entry fixture and refused a deep unselected input (run 20261227T071404952Z-83291-95oo4h).
