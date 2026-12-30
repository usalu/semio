# Size of the native seal

State 23 Dec, 17:45. The proposal follows when the breakdown of a real seal is there.

## Known

- Native seal: 214,156,504 bytes, limit 134,217,728. Refused, nothing kept.
- File lists: about 42 MB once each, estimated from the 22,054 saved contracts with the rule of the schema. So about 170 MB are project rows and the end row. Not broken down.
- One reference to a list takes about 118 bytes (a digest of 64 characters, a length and an offset).

## Both writers, by reading

- Both write the same rows: lists, one row per project, an end row. Both put the files of every contract back into the row and then share equal runs of files.
- The native writer keeps the dependencies of a target as `closureOf` and one table in the end row. The TypeScript writer has no such table; it writes what it is given. Whether that is the full list of names was not checked.
- The TypeScript writer returns **no assembly and no message** when it is above the limit (`publishGenerationAssemblyV1`, `unavailableAssembly`). The generation is then sealed without it.
- No TypeScript seal to measure: `repo show projects` answered on 23 Dec, 17:38, that this machine holds no sealed generation of the whole workspace. The bytes per field of the TypeScript side need the later TypeScript seal.

## Time of assembling, first sample (30 s in, 1,331 readings)

Shares of the seal's own work in that moment, not of the whole phase:

| Work | Share |
| --- | --- |
| Compacting the input groups (exclusions against paths) | 22 % |
| Reading the crates' source sets | 22 % |
| Sorting the dependency list of every native target by UTF-16 | 13 % |

The sorted list was only used to ask whether it is empty. In the copy it is now asked once per project and scope, names are compared from their first difference, and a path is split into characters once per group. Not compiled yet.

## The slow project (samples at 150 s and 240 s)

- Every reading of both samples (2,172 and 2,137) lies in `include_roots` of the input precision, about three quarters of it in the check of the exclusions. The counter stood at project 3,665 of 5,826 all that time.
- Cause, by reading: targets checked with the root `tsconfig.json`. It has 2 include patterns and 24 exclusions. For every such target the tree was walked twice, and for every path each exclusion was parsed again in two forms.
- Changed in the copy: a pattern is parsed once, include patterns with the same start folder share one walk, and the program of one `tsconfig.json` is kept for the other targets of the project. Result unchanged by design; checked by the shared cases when compiled. **Not compiled, gain not measured.**

## How to measure

`python3 -I seal-size.py <assembly .graph>` prints bytes per kind of row, per field, per kind of entry, repeated parts and the compressed size.
