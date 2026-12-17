# Oversize clipboard mounted notice diagnosis

Run 20261213T144438286Z-67692-z0zssz reached the real user-origin Paste route and recorded clipboard-image-too-large with 1258292/1258291 bytes. It recorded no Paste guest invocation. This proves refusal and dispatch suppression, not visible notification.

The original probe waited for exact text as a standalone element. The info TransientNotice renders the message as a direct text node inside a status div that also contains a Close button, so exact element text includes the button text. The notice auto-dismisses after four seconds; the empty postmortem after 90 seconds cannot establish it was absent. Unrecognized locale additionally renders both languages together. The shell refusal table admits this user-origin reason and the ordinary settle path calls the transient notice callback, subject to throttle; the trace has not observed that callback or a visible notice.

The ticket browser probe now installs a MutationObserver before dispatch, records the direct message text, role and layout visibility, and accepts English, German or the bilingual fallback. Its syntax and anchors passed run 20261213T145426474Z-43310-itoc3s. No browser was started and no visible-notice success is claimed. Repeat the same headed candidate only when the shared browser slot is available.

## Mounted Refusal And Recovery Verified

Headed normal React 6184 `20261213T145708361Z-47113-uy0kib` recorded exactly one visible English size notice with `role=status` for a 1,258,292-byte external PNG clipboard item against the 1,258,291-byte limit. Layer IDs and all original 512 × 512 pixels were unchanged. A subsequent valid 6 × 4 system PNG Paste matched independent Sharp full-image RGBA, Undo restored the original export, and Redo restored the pasted image. The substage exited zero. The public fixture used an isolated synthetic clipboard event. The previous missing-notice result came from exact text matching against the notice plus its Close control. A second attempt observed the actual notice and exact rejection state, then stopped at a fixture-only missing baseline variable in the valid follow-up. Both fixture defects were corrected.
