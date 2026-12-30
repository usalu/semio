# Retained admission for standalone Layout

The production Layout graph validator now has a standalone mode. It checks document and page Drawing references cooperatively and refuses owned Drawings that require a package. It then applies the existing graph rules. Package and owned graph validation continue to validate their Drawing references using the regular mode. Synchronous Layout JSON import and export use the same Drawing refusal message.

The production original JSON receiver exposes a read-only loan of its ready typed output. It returns no value during parsing, after failure, or after handoff starts. A validator can bind to the exact original projection and return its alias before the receiver transfers or retires the document. This avoids copying the parsed graph into a second owner for validation.

## Verification

- The isolated receiver suite passed 18 tests. Its owned handoff case borrows the actual ready projection, obtains and closes a validation alias through the original scheduler, and checks that the receiver delivers the same value after that alias closes.
- A Layout model test adds the same four standalone JSON cases to the real retained validator with a 64 KiB turn allowance and checks its closure accounting. Rustfmt parsed the edited sources. The native Layout model test could not execute because the shared Store source closure still has unresolved `replay_large_source` and `replay_probe` modules.
- All four existing TypeScript Tender-to-Layout standalone fixture cases still passed.
- The release build is live and waiting on host graph memory. The Pages checkout still contains the original standalone build.

The renderer-facing Layout natural file codec and native PDF commands are still pending. Native PDF source recovery now validates exact editable source bytes under the agreed attachment name and rejects duplicate or oversized recognized files. See [PDF source recovery](native-pdf-source-recovery.md) for executable coverage and the writer/parser dependency.

## Native-file host retirement quote

The natural-file host now asks the decoder to quote original-source cleanup using the current turn's body allowance. A refused quote is propagated as an error. The glTF and TXT decoders and the host fixture use the same signature. glTF no longer hardcodes a 4 KiB body or converts a failed quote into absence of original cleanup. The host fixture records the quoted body and compares it to the actual cleanup turn. The Rust sources passed parsing. The Store dependency prevents executing the connected host fixture.

The isolated receiver now also drives a pre-handoff validator, closes its alias before transfer, and closes it first after either refusal or cancellation. The three validator cases passed through the real scheduler with a generic typed value. The Layout-specific adapter draft calls the real retained validator and posts the validation receipt on success or semantic refusal. It still needs compilation with the actual Layout model and registration in the mounted host.
