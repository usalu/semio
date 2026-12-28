# Shell integration and editor ownership

## Document transfer

- Recovery now receives a boolean result and a receipt once the captured archive is published. A failed secondary save warns separately. The application considers a visible imported document accepted, even when keeping a second browser copy fails. This avoids reopening the same working copy twice. Rejected, cancelled and retired attempts leave the recovery request pending.
- A file picker belongs to the editor activation that opened it. A switch of window within the same editor can preserve an import. A switch of program invalidates its outstanding picker. Archive tasks release reservations and dispose of unpublished instances and file storage.
- Portable export checks that the original app can reopen the captured archive in a temporary instance. Background saves skip that load when there are no attached files. The size check uses the repository's existing archive and member limits. The export action of a size warning checks the plugin, app, instance and open entry before invoking the active transfer service.
- Failure notices use the existing localized refusal vocabulary. A guest diagnostic retains the app's specific text. The shell preserves the resulting message without a second formatting pass.

## Browser controls

The document list uses wrapping shared rows and one bounded scroll region. Controls have a minimum target height of 24 CSS pixels with a pointer and 44 with coarse input. The name field, confirmation and cancel button share edges. Escape dismisses the active prompt and returns focus to the initiating row action. Requests are ordered by revision, while app, path or open document changes reset list state. Pending deletion belongs to the matching app, folder and document key. Failed rename, removal and download operations report an English or German notice.

The opening screen makes the covered editor inert. It restores the previous editor focus when the cover clears and keeps unrelated windows usable. Narrow loading and failure surfaces scroll with the actions reachable.

## Contributions and labels

A contribution or registration is tracked per plugin and instance. Content can be shared within an editor without suppressing a delivery to a different plugin with the same numeric instance. A failed delivery can be retried. The most recent scoped pack for each receiver replaces its previous generation. The app's own commands determine whether a structured Workshop catalog or a JSON contribution payload is delivered. Window actions cannot act as catalog receivers. Manifest labels resolve the selected terminology and language, using all available translations when the locale has no match.

## Checks and boundaries

| Ticket runner | Observed result |
| --- | --- |
| archive-ownership.cjs | 11 import scenarios passed, including a retired picker, cancellation, retry and publication failure |
| archive-readback.cjs | 7 reader cases passed, including cleanup and cancellation |
| save-export.cjs | 6 cases passed, including changed plugin, app, instance and closed document |
| activation-notice.cjs | Both locales, guest diagnostic and cancelled activation passed |
| document-list.cjs | Chromium passed pointer and touch at 172, 320 and 900 pixels. Covered list, rename, delete, Escape, focus, localized errors, stale folder replies and scoped removal |
| opening-gate.cjs | Chromium passed loading and failure at three sizes with pointer and touch, sibling input and editor focus restoration |
| app-contributions.cjs | Overlapping owner, retirement, registration retries, payloads and locale cases passed |
| catalog-wire.cjs | 14 existing publisher and catalog cases passed using repository codecs and a synthetic Workshop stress fixture |
| form-types.cjs --extended | 33 selected modules passed the isolated check |
| Regression probes | Form ownership, controls, shortcuts, browser layout, editor routing, document framing and navigation passed |

The ticket runners use controlled ports, including test storage, plugin and bridge calls. The browser probes use the repository theme and shared rows. The opening screen probe supplies a native button port. The TypeScript harness has a partial dependency graph and filters unresolved or incomplete context diagnostics outside its strict inputs. These checks do not replace the project build or native device checks.

Repository test run 20261227T074608830Z-72070-19krqm was cancelled with exit 130 during live source promotion after the 300-second MCP timeout. A blocker report was submitted. There is no passing full shell or cross-platform result.

## Remaining integration gaps

A scan of relative TypeScript imports in renderer elements found the following absent targets at the end of this pass. Counts are importing files. This scan excludes tests, package aliases and non-TypeScript assets.

- `🌐️World3dHost/🌤️view-environment/🟦️.ts` (5)
- `🌐️World3dHost/🌤️view-environment/🟦️.tsx` (1)
- `🌐️World3dHost/🖼️picture/🟦️.tsx` (1)
- `🎞️rig/📍️rest-pose/🟦️.ts` (1)
- `📚️DocumentLibrary/🗄️browser-documents/🟦️.ts` (2)
- `📚️DocumentLibrary/🧭️session/🟦️.ts` (3)
- `📚️DocumentLibrary/🪝️shell/🟦️.tsx` (11)
- `🧱️elements/🌐️LanguageSwitch/🟦️.tsx` (1)
- `🧱️elements/📚️DocumentLibrary/🟦️.tsx` (1)
- `🧹️unload/🪝️update/🟦️.tsx` (1)
