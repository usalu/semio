# Start of the shell from live after the UI merge (27 December, 11:26 to 11:34)

Page: `shell-start-build.ts` bundles the repo's own test mount (`🧪️tests/🪆️embedded-browser/⚛️oracle`) of the real `FrameworkOsShell` from live; served locally, opened in the built-in browser.

| Case | Result |
|---|---|
| Live after the merge, two shells (EN, DE), no plugin | both open, no console error; settings and command clicked, simulated keys sent |
| Same bundle with the state file from before the merge | crashes at once: `TypeError: Cannot destructure property 'held' of 'core.keyboard' as it is undefined.` |
| Live at 11:33 with the built Flow plugin of 12 September | shell opens; the plugin is refused, so no document (`shell-start.jpg`) |

Only console error of the third case (warnings and errors were recorded):
`program load failed flow SemioFaultError: plugin.descriptor-invalid: malformed io entry declaration: IO contract fields do not match` (`descriptorFault`, `readPackageIoEntries`, `fetchDescriptorManifest`).
No error names `documents`, `keyboard` or `inputBarrier`.

Not run: a playground through the repo's command, and opening a document.
- `note-react-agent` (6080) serves `.cache/native-mcp/src`, a copy that no longer has the renderer, not live.
- `draw-react-native` (6064) was started; it exited with code 126: macOS does not let the shell script started by the app read `Documents`.
- The playgrounds that start through `repo` build their plugin with Cargo first; load average was 52 on 10 cores and Cargo on the hub is not mine to start.
