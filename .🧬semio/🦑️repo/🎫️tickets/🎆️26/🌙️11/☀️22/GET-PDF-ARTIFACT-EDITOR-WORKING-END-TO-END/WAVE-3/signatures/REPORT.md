# 🔏️ PDF digital signatures (2026-12-24)

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`.

## Patches and order

1. `certification-roles.patch` (9 files)
2. `check-progress.patch` (10 files)

Both applied with `git apply --check` to the live tree at 2026-12-24 20:10. They share no file with each other, so either can be left out. `make-patches.py <pristine> <modified>` regenerates them.

### Merging with the other WAVE-3 patches

- `certification-roles.patch`: no file in common with any other WAVE-3 patch.
- `check-progress.patch` shares files with `content/1-document-compare`, `content/2-alt-text-accessibility` and `recovery/3-view-memory`. Apply it **after** them; every edit of mine is an addition of one item:
  - `🔭️view/🎬️actions`: append `"check-signatures"` to `VIEW_ACTION_IDS` and `VIEW_ONLY_ACTION_IDS`, its label `("Check Signatures", "Signaturen prüfen")` at the matching position of `VIEW_ACTION_LABELS`, one `view_intent` arm and one argument arm. The three array lengths are one more than whatever they are then (after content/1: 53, 24, 53; my hunks say 51, 22, 51).
  - `🔭️view`: variant `ViewIntent::CheckSignatures` and its arm in the no-op group of `reduce_view`.
  - `🧱️model`: `"check-signatures"` in `PAGE_ACTIONS`.
  - `✏️editor/🦀️.rs`, `🧰️kit/🧾️pdf17`: `"check-signatures"` in the command roster and in `transient_tools`.
  - `🫧️transient/🧵️work`, `🔭️reader`: continuation helper, one early branch, the tool id, the new `render_signatures` arguments.
- `Cargo.lock` of the PDF workspace: `semio-s-artifact-stdio-pdf-native-save` gains a dependency on `semio-s-artifact-stdio-pdf-signature` (path packages only). Run the update command the build prints if it refuses the lock.

## What the patches change

**Certified saves (`certification-roles.patch`).** `signature::permits` (which accepted anything carrying `/FT`, `/Fields` or a widget subtype) is removed. The save route calls `verification::changes::permits`, the same role analysis verification uses. Three holes found in that analysis while reusing it, all closed:

- an object with no role in the signed revision could take one from the update (page content listed as a widget appearance or as a field counted as form filling);
- anything a page draws with can no longer count as appearance, metadata or validation data;
- a changed comment appearance now counts as a comment (level 3), not as form filling (level 2).

Test: `a_certification_is_judged_by_the_role_of_each_restated_object`, 12 language-agnostic cases in `🧫️fixtures/⚖️permissions.json` (page posing as a field, typed and untyped; content rewritten under an appearance or field list; moved field; comment at levels 2 and 3; ...), judged at levels 1 to 3 both as appended rows and as a whole revision.

**Signatures panel (`check-progress.patch`).** A check is remembered per document state (4 states) and advances in slices: graph digest 256 KiB, file copy 1 MiB, verification 256 KiB. A render spends at most 8 slices; larger files show "Not verified yet — N %" with "Check signatures" and "Cancel check" (view action `check-signatures`, which re-dispatches itself 4 slices at a time). Unsigned documents are never hashed. English and German. Three tests in `🔏️signatures/🧪️tests`.

Still one blocking step each: `signature::inspect` (once per state), parsing the file (`Revision::read`), and re-parsing the signed revision after each signature. A file over 8 slices needs one click: a render cannot dispatch.

## Test results

**Nothing has been compiled or run.** Every test named here, including the 6 original ones and the 4 signing tests against openssl, is unrun; all fixture verdicts are unproven; the patches were only syntax-parsed and checked with `git apply`. The single cargo gate was held by one build from 17:32 on and the run queued at 16:40 never started.

On the coordinator's request two queued runs were withdrawn. The third (`sigcopy`, the signature tests with `signing` on the patched copy) started once, compiled 45 framework crates without an error and was terminated (exit 130/143) before reaching the PDF crates. A second attempt was terminated the same way while waiting. No run of this work is queued any more.

To run after merging:

```sh
sh "$T/cargo-gate.sh" signature test --lib --no-fail-fast --features signing --manifest-path "$PWD/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml" -p semio-s-artifact-stdio-pdf-signature
sh "$T/cargo-gate.sh" sigpanels test --lib --no-fail-fast --manifest-path "$PWD/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml" -p semio-s-artifact-stdio-pdf-page-editor-panels
sh "$T/cargo-gate.sh" sigsave test --lib --no-fail-fast --manifest-path "$PWD/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml" -p semio-s-artifact-stdio-pdf-native-save-original-tests
```

The third matters: it holds the existing certified-save cases, which the stricter role analysis could now refuse (for example if a form fill restates more field keys than `V`, `AS`, `AP`, `M`, `DA`, `I`).

## Signing: left off

Nothing new is mounted and no product crate enables the feature `signing`.

- The private-key arithmetic is home-made, has no blinding and no timing measurement.
- The preferred replacement does not exist: there is no crypto host port for plugins (no WebCrypto use in the framework). Note for its design: WebCrypto `sign` hashes the message itself and has no "sign this digest" call, so the port should take the signed-attributes bytes.
- The unmounted UI (`🖼️page/🔏️signatures/🖊️signing`) sends the key file as an action argument, so it would pass through the command route; "never persisted or logged" is not established.

## Trust: unchanged

Identity always reads "not verified". Adding trusted certificates needs a picker, local-only persisted storage and removal; that is not small.

## Not verified anywhere

- No independent PDF signature validator is installed (no pdfsig, no pyHanko); openssl checks the CMS layer only.
- Served app: the panel, progress and cancel were never seen running.
- Revocation, timestamps, DSS content, name constraints, policies, FieldMDP field lists, content hidden inside the signed revision, a signature removed by a later update.
- Window-law test (`every_window_owns_the_view_actions_its_rows_fire`) does not list the signatures window.
