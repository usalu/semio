# Sourcing Overlay Dependency Alias Audit

## Observed state

A read-only check found `react`, `react-dom`, `@types/react`, and `@types/react-dom` dangling in each of `🏢️semio-tech/node_modules`, `🌎️hub/node_modules`, and `♻️mit-bestand/node_modules`: 12 links. All point into missing `.cache/b/d/m/j/8339e70a58c593ba27cb/node_modules`. The root `node_modules` points at generation `a1806829b71d992496b2`; its corresponding four entries resolved at this sample. The three top-level `node_modules` themselves resolve to their own managed generations. The current root's presence does not authorize relinking these entries by hand: identity, dependency recipe, singleton sharing, scope ownership and live readers must be checked by the managed producer.

## Official recovery route

The supported scoped sync syntax is:

```sh
repo dependencies sync --scope '🏢️semio-tech' --scope '🌎️hub' --scope '♻️mit-bestand'
```

This selects the three manifest-owning workspace paths together. The dependency source-owner planner expands the requested set through its declared provider closure and retains its normal generation and reader custody; `sync` uses locked inputs, whereas `lock` changes locks and is not the appropriate repair. The root owner is `.`; do not assume manually adding it or substituting its current path repairs these scopes. A scoped sync may still report a current-state fast path or a precise failure; independently verify its actual terminal result and all 12 link targets afterwards before retrying retained preparation. The command can perform real installation/publication and affect concurrent readers: this audit did not execute it, and the supervisor must use normal admission and managed custody while existing builds run. Do not copy, remove, or repoint generations manually. `repo dependencies ensure` checks the general environment and is not an explicit repair selection for these three scopes.

## Overlay diagnosis and limits

The source of the refusal is `dev/📸️cut/🔗️dependencies/🟦️.ts`: `requirePinnedWorkspaceBindingsV1` calls `realpathSync(from)` on every source binding before it can classify a resolved `.cache` target as external. A dangling external cache alias therefore throws. `landBindDependenciesV1` currently catches binding failures, but the subsequent pinned verification does not; a missing alias must not silently be counted as a valid destination. `requireBoundedWorkspaceBindingPathsV1` is a separate bound and scope scan, including generated-cache exclusions. The earlier `.vite` issue is distinct from these package aliases.

A blanket `catch`/skip for any unresolved source would also skip a broken workspace package or unknown link before proving its category, weakening the overlay's guarantee that workspace package imports resolve inside the captured overlay. A hypothetical narrow fix would require proving via bounded link-aware lexical inspection and permitted generation-root identity that an unresolved alias is outside the workspace-source package namespace, preserving the existing checks for workspace bindings, refusing indeterminate/escaping links, and explicitly representing omitted external dependencies rather than presenting them as valid. Even then, if the selected Sourcing workload needs the omitted React package, runtime resolution can fail. Fresh neutral fixtures and an independent oracle must cover broken workspace links, external missing links, deceptive paths, nested scopes and valid retargets. This is a proposed design investigation, not an established safe bypass; managed dependency repair plus verification is the currently supported route.

No dependency sync, build, browser, file mutation, or product edit was performed during this audit.

## Scoped repair attempt

The exact three-scope managed sync exited 1 with the authored Bun lock unchanged. It reported the stale React singleton generation during ready verification, then failed on a missing retained path `bd2fe91076c1fd4b7dd6` after the ownership inventory. All twelve affected package manifests still fail to resolve. The current root provider `a1806829b71d992496b2` resolves all four singleton packages. Only six exact generation directories are currently present. This evidence calls for repair of recorded generation handling in the managed dependency owner before rerunning the retained launch.
