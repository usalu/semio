# Password-protected Open File: browser steps

Flow: Open File picks a protected file, the import is refused with `natural-file.secret-rejected`, the shell mounts a modal (framework `UIDialog`, source `ShellHost/🔑️secret-prompt/🟦️.tsx`), the retry sends `%SEMIO-OPEN-SECRET-1\0` + u16be length + password + file bytes.

DOM contract (Playwright-style selectors):
- Dialog: `page.getByRole("dialog", { name: "Password required" })` (de: "Passwort erforderlich"). Described by the body text `“<file>” is protected. Enter its password to open it.` (de: `„<file>“ ist geschützt. Gib das Passwort ein, um die Datei zu öffnen.`).
- Password field: `dialog.locator('input[name="secret"][type="password"]')`, labelled by the group label "Password" (de "Passwort"); `autocomplete="off"`, `required`, focused on open.
- Buttons: `dialog.locator("#ui.dialog.submit")` named "Open" (de "Öffnen"), `dialog.locator("#ui.dialog.cancel")` named "Cancel" (de "Abbrechen"); use `getByRole("button", { name: "Open" })` rather than the id selector if CSS escaping is a nuisance (`[id="ui.dialog.submit"]`). Open is disabled while the field is empty.
- Wrong password (second and later prompts): `dialog.getByRole("alert")` with text `The password is incorrect. Try again.` (de `Das Passwort ist falsch. Bitte erneut versuchen.`); the input then has `aria-invalid="true"` and `aria-describedby` equal to the alert id. The first prompt has no alert.
- Enter in the field submits; Escape or Cancel cancels: the shell then shows the notice `Opening “<file>” was cancelled; nothing was opened.` (`data-notice-code="shell.documentTransfer.open-cancelled"`), not `file-open-failed`.
- Success: dialog disappears, notice `Opened “<file>”.` (`shell.documentTransfer.file-opened`).

Journey (journey-kit):
1. Trigger Open File with the encrypted PDF (file chooser or drop).
2. Wait for the dialog by role/name; assert focus is on the password input and no alert exists.
3. Type a wrong password, press Enter: expect dialog still open with the alert, input `aria-invalid=true`.
4. Type the right password, press Enter: expect dialog gone and the editor opened.
5. Cancel variant: repeat to step 2, press Escape, expect `open-cancelled` notice and no new document.
