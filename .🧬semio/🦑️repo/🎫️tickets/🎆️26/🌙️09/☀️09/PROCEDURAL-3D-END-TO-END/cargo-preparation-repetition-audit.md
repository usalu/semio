# Cargo Preparation Repetition Audit

The active serial log shows the framework schema `generate` recipe in consecutive synchronization children. The log does not establish that their complete inputs, environments, and outputs are identical.

`prepareComponentOwnersV1` constructs a separate Cargo preparation invocation for each component pass, preserving manifest, profile, target, and package selection. Synchronization selection uses the owner manifest and package names; profile and target do not enter that selection. Receipt paths bind the repository root, owner manifest, and sorted package names, so separate selections do not share a receipt.

Inside each child, `preparationPlan` creates a fresh `executed` set and deduplicates a recipe by script and command only within that child. It executes each reached recipe before `preparedPair` computes and compares its synchronization receipt. Consequently, a current receipt can avoid Cargo update and locked fetch but cannot avoid the recipe. Fast witnesses are only published for selections without recipes, and the witness check rejects recipe-bearing hashes. The driver comment about a witnessed current receipt therefore does not describe the recipe-bearing case.

A safe cross-selection optimization would need an independently persisted producer observation binding the producer, working directory, relevant environment, program and resolver closure, observed dynamic inputs, and output contents, with custody and currentness verified under the appropriate exclusive preparation lease and with closure revalidation. Matching the log label or borrowing a workspace receipt is insufficient. No small, verified live change was identified; the active launcher and locked recipe should remain untouched.

References: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` lines 233–250; `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts` lines 405–446 and 503–529; `🛠️preparation/🟦️.ts` lines 89–108; `🛠️preparation/👁️witness/🟦️.ts` lines 77–100.
