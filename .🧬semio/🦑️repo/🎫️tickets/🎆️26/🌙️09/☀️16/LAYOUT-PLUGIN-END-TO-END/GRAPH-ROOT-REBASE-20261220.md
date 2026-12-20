# Graph Root Rebase Recovery

Restored the missing authored g1-m21 root-rebase owner, SHA-256 `4e2ad249899f79675c916e060cca3c14f3af1966937e7d091ad659b135c92877`, and its authenticated companion test and fixture without overwriting existing files. Its direct dependency exists; all 75 literal relative import targets in the graph load root exist. The focused authored test passed three cases and 18 assertions, including POSIX and Windows lane relocation. No native build was launched.
