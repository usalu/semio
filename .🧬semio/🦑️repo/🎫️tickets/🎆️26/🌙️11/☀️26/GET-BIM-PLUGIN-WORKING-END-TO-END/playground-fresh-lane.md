# Fresh playground component lane

The root `dev playground` request now accepts an explicit `--fresh-lane` for browser and native playgrounds. The selected playground host is prepared in the component driver with `freshLane: true`, even when a publication already exists; other missing components retain their ordinary pass. The flag composes with the React prototype `--published-emitter` option and is refused with `--source-cut`. The default request is unchanged. For example:

```sh
repo ./📜️script.ts dev playground bim react prototype --fresh-lane
```

The lower component driver already implements fresh-lane ownership; a direct driver call failed because it did not have the original parent process capability. The new route forwards the existing flag under the normal issued playground invocation and applies it to the selected host closure rather than resetting shared stores.

Portable parser and pass-selection fixtures, independent AJV request-schema checks, and existing dev and source-cut regression suites passed 21/21 through the light Bun runner. No component build or stale-artifact cleanup was run here. A fresh tooling snapshot and the actual component build must still verify that the retirement-contract compiler metadata is rebuilt and contains the missing method.
