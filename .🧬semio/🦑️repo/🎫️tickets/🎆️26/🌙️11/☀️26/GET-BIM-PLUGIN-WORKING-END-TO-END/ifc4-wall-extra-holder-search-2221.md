# IFC4 Wall Extra Holder Search

ModelSnapshot uses RetainedOrderedMap fixed-page ordinal access. Its prior keyed properties.get call performs a binary search with whole-key comparisons. The staged IFC4 holder search instead borrows the original wall key and one original holder key through paid fixed-page reads, compares at most one byte per turn, and retains an exact found ordinal or absence. The writer uses that result to obtain the set count; unsupported source implementations refuse. This removes the prior 2048-turn prepayment and keyed lookup from the count phase.

An isolated Rust test compiled the actual search body with stubs and passed found and absent cases over 180 holders, long common prefixes, denial, cancellation and changed extent. IfcOpenShell independently confirmed both pinned House captures contain the authored exterior wall type #272; the source asset places its property holder at sorted rank 6. The staged overlay passed source verification. The repository crate and paid fixture were not run.

The follow-on IFC4 values path now reuses the matched holder ordinal, reads the set and each property through paid fixed-page views, compares names and copies the rating bytewise, and captures the Boolean and real scalars. It does not call the old whole-key values reader or its eight-holder restriction. The IFC2X3 path still uses that separate reader, and wall-index-dependent outer charges require separate work.


The reproducible large-source test compiled the actual staged snapshot view methods and scan bodies with the live fixed-page map implementation and minimal stubs. It found holder 129 of 180, read the three values with one retained item and at most 64 work per turn, and checked a missing holder. This is not a full writer or repository fixture run.


## Material property commit prerequisite

The shared material property append remains an atomic 64-work authentication, and four publication sites also debit a separate retained boolean immediately before its retained row. Private stage `bim-material-property-commit-prearm-2221-delta` (manifest SHA-256 `71aed157dd551a53f4f70e7fa0fd6754360428efc756b24ef905540bd679997d`, object `a100ed4b65abd062d7fe13ca4c92429b1c53b06c11c1d272e7193855a7bba3a5`) pre-funds the arm and completion transitions on a distinct turn for the common, thermal, authoring, and wall-extra paths. Rustfmt parsed the standalone postimage with child modules disabled, run `20261213T223250225Z-20827-s287ug`. This is a prerequisite only: the row authentication and graph-tail commit have not been split, the six-stage native source overlay verifier passed in run `20261213T223323447Z-20961-o47njl`; typechecking has not been run, and the complete route is not proven. The predecessor and each staged string must be authenticated incrementally while bound to the same donor, graph, kind, and previous row before append; the commit must recheck the graph tail.
