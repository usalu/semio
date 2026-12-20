# Process Playground Readiness Preflight

At inspection `process-playground-live-0502.log` was still in `playground:stage:boot-components`, reporting zero of one components staged. This is not a browser readiness signal.

After boot component staging, the root playground route validates the activation receipt and calls the React `ServeScript`. That owner seeds its instance, starts Vite, waits for TCP readiness, publishes its serving lease, and emits `[dev] serving <variant> for agent <owner> at http://127.0.0.1:<port>`. An existing owned serving lease instead emits `[dev] <variant> <profile> is already served for agent <owner> at <origin> (pid <pid>)`. On a devcontainer the logged bind host can be `0.0.0.0`; its reported port can be reached through loopback. Keep the owner running during verification; it releases its serve instance on exit.

The ticket verifier's Process3D document tree key `process3d-play-document.tree` matches the editor panel and existing witness fixture. The editor declares Drilled Plate/Gebohrte Platte and Timber Beam Joinery/Holzbalkenverbindung as examples, and its tree containers default open. The shell's example selector is the navbar example select, and fresh browser contexts select locale from browser language unless a locked locale or persisted preference has precedence. The script creates separate fresh contexts for English and German.

No selector or locale mismatch was established by source inspection. The script accepts any local HTTP URL supplied to it and does not itself prove that it belongs to the playground process; use the exact origin from the owned serving line rather than a guessed port. Actual DOM, selector ordering, document change, and both locales remain unverified until the live browser run.
