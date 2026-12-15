# Playground grant sizing

## Root cause
`repo ./📜️script.ts dev playground ...` is a root command. `📜️script.ts` books it through `withRootCommandCapacityV1`, which asks for `policy.kinds.script.megabytes` (768 MB, the flat command grant).
Only rows with `serviceMegabytes` (idle services such as `dev mcp stdio`) get a different size, and only those learn a measured footprint (`learnResidentFootprintV1`).
The playground row had neither. Its grant was therefore fixed at 768 MB and never learned. The "sized at N% of the default" line comes from the build path, not from this one.
The playground validates sessions and generates inputs at 850 to 1100 MB. The warden was correct to end it: it held 1083 MB, above its grant. The fault was the grant, not the warden.
Warden thresholds are untouched.

## Fix (schema first)
- `🛰️resident-servers/🧬️schema/🔣️.json`: new row field `grantMegabytes`, the declared grant of a resident command that works while it runs.
- `🛰️resident-servers/🔣️.json`: `dev playground` declares `grantMegabytes: 1280`.
- `🛰️resident-servers/🟦️.ts`: new `residentGrantMegabytesV1(args)`.
- `📜️script.ts`: a command with a declared grant passes `megabytes` to `withRootCommandCapacityV1` as a plain command (not `service: true`). A service row keeps its own path.

## Not done
Recording the peak of a warden-ended run so a later estimate covers it. Playground runs are not learned today, so there is nothing to feed. This would need a learning path for non-service resident commands.

## Test
Added a case to `🛰️resident-servers/🧪️tests/🟦️.ts`. It checks that the declared playground grant is above 1083 MB and above the flat grant, and that other rows are unaffected. It also checks that the live grant holds exactly the declared size with operation `command`.
`bun test` on that file: 9 pass, 0 fail.
No cargo, and no other test files run.
