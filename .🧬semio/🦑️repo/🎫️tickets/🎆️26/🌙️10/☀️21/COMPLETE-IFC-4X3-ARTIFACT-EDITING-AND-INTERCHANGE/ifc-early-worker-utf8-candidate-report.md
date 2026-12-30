# Earlier-edition worker UTF-8 candidate

The R138 source-pinned in-memory overlay moves full fatal UTF-8 decoding for IFC4/IFC2X3 to the existing edition worker and retains the shared bounded read for IFC4X3. This is a ticket-only candidate, not an installed release.

Two independently emitted raw candidates, `🗑️generated/ifc-early-utf8-a` and `🗑️generated/ifc-early-utf8-b`, match byte for byte across the eight assets (build runs `20261228T163023777Z-93331-15aovf`, `20261228T163029455Z-93461-f6h0qs`). The standard Pages inventory manifest digest is `35de2b359a19e48ce24905ba4603b9d158efe33cabed85d13364e0f0a1af8b57`; 6,339,802 bytes (`20261228T163328590Z-97849-6q4n52`). Strict source-shadow TypeScript passed `20261228T163034940Z-93575-t7q9t8`.

`ifc-early-worker-open-jsdom.ts` drives the real application opening path with a controlled worker protocol: original earlier-edition Blob forwarded without a full main-thread stream, typed encoding failure shown, then real IFC4X3 parse and shared read (`20261228T163247947Z-96831-rkcl22`). The error is intentionally injected in that test; actual late-invalid decode is independently covered in the worker test, whose baseline and shadow receipts are `20261228T162418001Z-83575-s3q7kp` and `20261228T162854737Z-90967-h0172z`. JSDOM is not browser verification.

The guarded installer preflight passed `20261228T163403350Z-98613-pb9rhx` using `ifc-description-v4-install.py --plan early-worker-utf8`. Four-file plan SHA-256 `cebfee17acda93a72da783f38038bfd9ca1a3c630db7329ae7881d112c01e828`, patch SHA-256 `efa86649aea85e6a2e0ac9a28241bb34cf0546562cee2d727a44106380f359f6`. The live files were not changed. Browser, export and publication gates remain with the release owner.
