# clone-copy (new test tool; only new files)

`sh apply.sh` checks, `sh apply.sh --apply` applies. No deletion, nothing existing changes.

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🪞️clone-copy`: clone copy of a checkout for sandboxed test runs. Every workspace and command link of every `node_modules` points
into the copy; installed packages are linked to the source's; a workspace link that would leave the copy refuses it (English
and German). Without it a copy that links `node_modules` as a whole runs the live code of every package imported by name.

    bun "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🪞️clone-copy/🟦️.ts" <destination> [source]

Tests 6/6 (python oracle over every link of the copy). One real run on live before the ticket folders were left out:
409825 files, 1504 workspace links, 6690 installed links, 2 omitted links, no refusal, 243 s, 56 MB peak.
