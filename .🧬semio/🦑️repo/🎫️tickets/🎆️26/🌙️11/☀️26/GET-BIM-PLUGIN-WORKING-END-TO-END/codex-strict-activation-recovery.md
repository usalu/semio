# Strict Activation Recovery

The repository-owned activation script can activate already published modules without invoking its build prerequisites:

```sh
repo ./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts activate bim react prototype
```

The script router registers `activate`; `ActivationScript` requires exactly `bim react prototype`, reads the published module and session, evaluates `stagedComponentFacts` under the default strict source policy, computes the module/support identity, publishes extension installations and atomically updates the activation receipt. It can affect a running server watching that receipt. Run it only after identifying and coordinating the actual runtime and publication being modified. `repo run @semio-tech/framework-os-dev:activate-bim-react-prototype` is the documented target but may run build prerequisites; the direct script is the narrow already-built path. Neither was executed here.

If the integrated build used a live tree and no matching immutable source bytes were retained, changed live files make a strict recovery against that published artifact unavailable: the source list contains hashes, not recoverable file contents. A fresh snapshot of the now-changed live tree cannot establish the earlier build's bytes. `SEMIO_DEV_STALE_COMPONENT_POLICY=serve` is expressly an admission of stale sources and cannot establish strict acceptance. The clean alternative is a new build and activation in a single held, source-proven generation, or a later live activation only if every source row again matches.

If an actual held generation exists, first establish its complete source identity independently: receipt source digest equals the canonical source list digest; every listed row matches the held root's actual bytes; the actual published module and receipt remain the intended build; and the held root is a valid workspace with all required catalog, runtime and dependency inputs. For a `checkout-snapshot`-contract capture, the owned snapshot script offers this read-only verification (replace the placeholder with the actual retained root):

```sh
repo ./🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📜️script.ts verify /absolute/held/snapshot/root
```

Its verification checks the capture, not whether the module's source rows belong to that capture; that separate comparison must have zero missing or differing rows. Keep the original hold for the entire use. Root-mode `snapshotRunV1` is not a way to select an already-held earlier generation: it advances a lane before starting the child. Its public API could wrap a future build and activation, but the normal `dev` command is outside the snapshot door's policy. Direct package script entry and arguments for such a wrapper would be `entry` equal to the absolute package `📜️script.ts` above and `arguments: ["activate", "bim", "react", "prototype"]`; the runner maps entry into its freshly captured lane and sets the workspace and machine-state environment. This has not been exercised for BIM and shares machine-state publications, so it is not a certified isolated recovery command.

Required acceptance evidence: complete capture proof and exact source-row comparison; publication receipt and WASM digest matching the actual served guest; default strict verdict `current` for BIM and required selected components; matching activation receipt and installation identity; no stale-served override; and real browser workflow against that same served generation. A fresh verdict against an old held generation demonstrates that generation's behavior, not that it includes any subsequent live changes.
