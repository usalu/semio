# RC1 Result

## Done
No source edits were needed. Peers had already fixed all four crates at the current tree.

## Verified-by
`repo cargo --store=shared --configuration=prototype -- check -p <crate> --tests`, exit 0 for each:
- semio-framework-replica-git
- semio-framework-repo-cache-status
- semio-framework-repo-cargo-generated-sources
- semio-framework-repo-command-release

## Not done
Nothing was edited. Tests were type-checked only, not run.
