# Pages acceptance custody

For final staging use `current-forms-release.ts --publish-after <successful-full-build-run> <native-run-file>`. This path validates the full build witness, passes both the build run and native evidence to `publish-forms.ts`, and copies and checks the witnessed distribution before packing. It then executes all discovered Chromium journeys on the packed preview, verifies the native run and stages the verified preview bytes.

The coordinator now refuses the former direct five-argument publication route before waiting for owners. Real `publish-forms.ts` staging requires both a full-build run and native evidence; dry runs remain available without them. The POC preview receipt is not a full-build witness. Use the `--publish-after` branch for final acceptance in the shared worktree. Focused validation: `20261228T063537718Z-65596-g5oh10` (24 passed).
