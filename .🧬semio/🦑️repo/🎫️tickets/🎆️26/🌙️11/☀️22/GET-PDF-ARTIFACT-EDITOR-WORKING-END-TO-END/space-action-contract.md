# Space Creation Action Contract

The guest descriptor from the staged 540a44cb2371 component has `/manifest/apps/2/commands/0` with ID `createArtifact` and ordered arguments `name`, `kindChoice`. Its `/manifest/apps/2/dialogs/0` has the same ID and arguments and submits that command. The previous recursive inspection counted both and rejected the valid descriptor. The descriptor shape is an app manifest with separate command and dialog arrays; the command matches the authored contract.

The staging validator now inspects only app command arrays and requires exactly one matching command with exactly the two ordered arguments. The neutral corpus covers the actual command-plus-dialog shape, missing or duplicate commands, wrong or reordered arguments, and unrelated dialog arguments. The test compares each case with an independent Ajv JSON Schema validation.

Validation: the focused browser-host staging test passed (56 assertions). It first failed on the actual command-plus-dialog specimen with the old validator. The probe against the retained transpiled Space component accepted the descriptor after the fix. Full activation is left to the owning task.

Files: `✏️s/🧑‍💻dev/🧩️catalog/🌐️browser-host/🏗️staging/🟦️.ts`, `✏️s/🧑‍💻dev/🧩️catalog/🌐️browser-host/🧪️tests/🟦️.ts`, `✏️s/🧑‍💻dev/🧩️catalog/🌐️browser-host/🧪️tests/🔣️space-create-action.json`, and this ticket’s `inspect-space-descriptor.ts`.
