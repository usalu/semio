# Adopting registered CAD browser modules

`production/adopt-cad-browser-module.ts` copies one already published ordinary release into a private instance after proving that it belongs to the exact registered CAD model. It uses the managed checkout and lock verifier, requires the sibling browser receipt with an ordinary null source-cut identity, and verifies the entire canonical file roster and transpile evidence. The binding must include the main core, generated JavaScript and bridge. The copy rechecks receipt identity, the completed private file roster, and the same model head before placing the module. Managed owner markers are excluded. Existing private modules must pass the same verification and are never overwritten.

```sh
repo tools exec --light bun -- <ticket>/production/adopt-cad-browser-module.ts cad <cut-root> <cut-sha> <lock-sha> <existing-private-instance>
```

The existing model verifier exposes its already verified evidence only when explicitly requested. Its standalone CLI output remains unchanged. The repository runtime, managed products and Pages were untouched.

The focused synthetic test uses a neutral roster with Python hashlib byte counts and SHA-256 values. The actual canonical verifier accepted the clean roster and refused a managed marker in the private copy, source-cut mismatch, extra file, byte mutation and absent required core. One Bun test and six expectations passed in `20261229T182706325Z-28691-2n0xby`. No real module adoption, activation, transpilation or build was run.

The adopter checks every verified member against the published 256 UTF-16 code-unit ceiling at both final and scratch paths before it creates the copy directories. A short numbered guard per authored component preserves exclusive adoption, and its scratch child has a fixed one-character name. The neutral fixture includes a short accepted path, a supplementary Unicode path over the ceiling, and a scratch-only overflow. Both focused Bun tests and all nine expectations passed in `20261229T185041196Z-2022-mu5t3j`. Python’s independent UTF-16LE encoder verified the three classifications. No actual adoption or build was run.
