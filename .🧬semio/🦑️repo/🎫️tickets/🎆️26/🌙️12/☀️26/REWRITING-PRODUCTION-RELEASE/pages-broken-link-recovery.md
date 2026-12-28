# Broken Pages link recovery

The published single-editor site includes a managed `404.html` with a localized alert and a link to `/?example=demo`. The release suite now navigates to an unknown deep URL, requires HTTP 404 and the English recovery alert, follows the editor link, and waits for both the Apply control and the computed first-step preview.

The ticket's loopback server now returns the generated recovery document with HTTP 404 for requests accepting HTML. Missing non-HTML requests still return a plain 404. The first Chrome run against the original loopback server returned HTTP 404 with plain text and failed on the missing alert (`20261228T115710322Z-62149-8515zm`).

The focused case passed against the incumbent receipt `98f1b4234abf38fe04f41c784f45588645a638b52e49065d992d61ae0d05d715` in Chrome (`20261228T115738946Z-63805-wc41t5`) and WebKit (`20261228T115749826Z-64467-76jw16`). A direct HTTP probe confirmed both the HTML 404 content type and link and the plain 404 for a binary client (`20261228T115804136Z-65177-gyev8c`). The disposable servers were stopped. The new test remains part of fresh candidate acceptance. The Pages checkout and publisher output were left intact.
