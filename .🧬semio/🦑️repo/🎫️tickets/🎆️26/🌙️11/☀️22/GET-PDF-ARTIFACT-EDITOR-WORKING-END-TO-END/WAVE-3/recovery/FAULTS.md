# Browser persistence faults found on the first static site (2026-12-24)

Site `http://127.0.0.1:6261/` (live TypeScript, PDF modules from before batch 2). `T` = the ticket folder, evidence in `T/🗑️generated/first-2`.

## 1 A second tab's write kills the idle tab's document

- Seen in `stale-en`, first tab (`console-stale-en-en-US.log`): after the other tab stored an edit, `error: [actor] original-turn.semantic module.vcs: deserialize error: malformed PdfMutation at offset 0: bad magic`, then `[os-shell] a document port could not be retired Error: actor-poll.terminal`, then every input is refused `actor-poll.terminal` (noteShellCommand, commitCheckpoint, insert-text). The document cannot be edited any more.
- Path, by reading: the other tab's write is announced on `BroadcastChannel`; the store worker listens and reads the folder again (`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🟦️.ts:163`, `watchBrowserFolderV1` to `state.revalidateFolder()`; wired in `🚪️artifact-open/🟦️.ts:48`). The guest then fails to decode an operation taken from that read (`bad magic`).
- Not determined: which side writes the operation without the envelope the guest expects, and whether the current PDF modules do the same. The order of log lines, not a controlled repeat, links the error to the other tab's write. No banner was observed: the step ended before it looked.
- Repeat: `sweep-persistence.ts tabs-en`.

## 2 Headless browser disconnected while opening a file from "Documents on this device"

- `library-en`: after the reload the last file was open and the first listed (pass). Choosing it and pressing Open ended with `library-en: browser disconnected`.
- Cause not determined. The console log ends on `DEBUGREFUSE reference actual=25127 quoted=53896` (a Save trace of the old modules). A crash report of `chrome-headless-shell` exists (`~/Library/Logs/DiagnosticReports/chrome-headless-shell-2026-12-24-202935.ips`, SIGTRAP), its time is two minutes after the disconnect, so it may belong to the shutdown. Memory was 81 % free afterwards.
- Repeat: `sweep-persistence.ts library-en`, watching the renderer's size.

## 3 Title empty after a reload (reported by the coordinator)

- Not lost by storage: `sweep-fidelity.ts new-en` and `rich-en` set and keep the title, confirmed with Enter, through a reload, in the saved file and in the field. Also kept: author, subject, keywords, XMP, page order and rotation, text, annotations, form values, attachments, outline, page labels.
- So the empty field was a value typed and not yet committed; the live TypeScript now commits on leaving the page. `sweep-persistence.ts title-en` checks that on the new build.
- Undo history after a reload is not decided: one undo changed nothing in the file, probably because it reverted a window activation.

## 4 An encrypted document cannot be saved after a reload

Product fault, seen on the first static site with `sweep-fidelity.ts locked-en` (`T/🗑️generated/old-fidelity`).

- What the user does: opens a password-protected PDF, types the password, edits, reloads the page. The document is there again with the edit.
- What the user then sees: Save File answers with the notice "The file could not be saved." and nothing is downloaded. The reason (`stdio.pdf.save-declined-security`) is only in the console; the editor's own explanatory sentence (`✏️editor/📄️document/🚨️faults/🦀️.rs:246`) is not what the shell shows.
- Expected: passwords are never stored, and the editor asks for the password again instead of refusing.
- Cause: the file's security (cipher, `/Encrypt` dictionary, `/ID`) is held only in the memory of the running module (`🧱️base/🔨️modules/🔐️encryption/🗝️custody/🦀️.rs:28`, `static CUSTODY`); the stored document carries just an opaque handle. After a reload `held()` refuses (`:67-68`), and the save plan ends with `SaveCause::Security` (`✏️editor/💾️native-save/🧱️program.rs:306-307`).
- Where the question belongs: the shell's Save, `🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx:406` `saveNaturalFile`, whose catch at `:497-498` turns every refusal into the generic notice. It can call the prompt that Open already uses (`core.openSecretPrompts.request`, `🏛️ShellHost/🟦️.tsx:484`) when the fault is `stdio.pdf.save-declined-security`.
- A prompt alone is not enough: the module has no way to take a password for a restored document. `custody::retain` (`:52`) needs the `/Encrypt` dictionary, the `/ID` and the cipher. It needs a command that authenticates the typed password against that dictionary and `/ID` and retains them, which means the two (neither is a secret) have to be stored with the document. Saving incrementally also needs the original bytes, which are held the same way.
