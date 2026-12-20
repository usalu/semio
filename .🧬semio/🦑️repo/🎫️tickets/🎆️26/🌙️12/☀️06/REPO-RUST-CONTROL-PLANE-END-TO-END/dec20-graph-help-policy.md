# December 20 Graph Help Policy

The shared `--graph-policy` help called `fresh` the default and said that `current` never waits. Native graph ingress defaults to `current`. The native current reader accepts both a whole graph and one project. The managed query route selects `current` for whole reads and `fresh` for a literal project selection. An explicit flag overrides the environment policy. Reading a sealed generation avoids rebuilding the graph and can still wait for read resources.

The English and German option text now describes the native and managed defaults. The compact runtime catalogue, compact native help catalogue, and bilingual help snapshot were regenerated from the authored catalogue. The scoped help test verifies the graph and all four show pages. Graph routing and query implementation files were not edited.

Managed test run `20261220T024418362Z-31603-3cz7or` passed 44 checks across seven files. It covered bilingual help, parity of the generated catalogues, command routing, literal project scope, and whole versus named target scope. No compiler, graph refresh or installation was started.
