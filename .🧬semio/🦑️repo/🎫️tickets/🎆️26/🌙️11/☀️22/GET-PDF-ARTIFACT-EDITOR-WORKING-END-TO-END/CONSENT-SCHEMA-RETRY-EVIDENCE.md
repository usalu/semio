# Consent Schema and Retry Evidence

The live blocked-consent Rust owner includes `🚧️blocked/🧬️schema/🔣️.json`; the JS owner and its tests import the same path. The file is absent. A lightweight direct import failed on that schema (run `20261209T154953294Z-9359-vb99ds`). Consequently the current official graph and repo source admission do not yet have the required live source; a retry cannot be declared ready on this evidence.

The JS consent probe also defaults its child to `🚧️blocked/🔎️child/🟨️.mjs`; that child is absent on the final check. It is not a Rust `include_str!`, so the explicit Rust-source scan does not cover this runtime dependency. Restoring the schema alone would not demonstrate that the protected-folder probe works.

No exact schema or child was found in the live source path, tracked index or reachable history, or `.cache` inventory. The NORM ticket `resident-consent-missing-source-2026-12-09.md` documents a prior fresh gate implementation and passing tests but does not contain the missing authoritative schema or child. The nearby `🔐️consent/🧬️schema/🔣️.json` is a different listing-consent contract, not evidence that it is interchangeable with the blocked gate's Policy, Step, fault and grant-pin definitions. Other peers may still be publishing the missing owners.

No consent policy, gate, install, graph or build was changed or launched. A retry should wait until the owner restores the intended schema and child, then verify the focused consent tests and live import before spending a graph or install attempt.

A peer subsequently restored both the schema and the child. Live JS import passed (run `20261209T155532757Z-11735-bnxa1r`); four focused schema, refusal and bilingual-message tests passed, with 31 assertions (run `20261209T155537857Z-11804-zf3qto`). This clears the observed consent import blocker; it does not prove the full graph, native install or every runtime path.
