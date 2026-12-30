# Tender Pages browser audit

The initial check used the live site in a new, isolated Chromium context. The subsequent interaction checks used the local Pages checkout over a temporary loopback HTTP server, again with a fresh isolated browser context for each action. No existing browser profile or user project was accessed. The local checkout was tested before the coordinating agent's numeric-draft fix.

## Focused numeric draft is lost on reload

On the initial site, change `Quantity 01.001` from `1` to `12.75` and reload without leaving the field. The reloaded value is `1`, although the header displays `Saved locally` while the draft is present. The numeric field's value is committed on `change`, so an active draft has not yet been journaled. This can lose a user's most recent edit when the page reloads or closes unexpectedly.

## First action click is lost after editing a numeric cell

On the local Pages checkout, change `Quantity 01.001` from `1` to `12.75` and click `Export` while the cell is focused. The edit is committed and the displayed totals update, but the export dialog does not open. A second click is required. The same first-click failure occurs for `New project` and `Project details`. In the same check, `Costs`, `Preview` and `Source` opened with the committed value on the first click.

## Additional observations

Rapidly entering `2` as the first quantity and `999` as its unit price with Tab between the fields persisted both values across a reload in the local test. A second-tab edit did not replace an actively focused numeric draft in the first tab during the short observation. These checks do not establish full concurrent-edit or offline correctness.

## Staged fix retest

The later staged build under the ticket’s `🗑️generated/site` was tested on loopback in fresh isolated browser contexts. While typing, the status changed to `Draft in this tab`. Reloading the focused field restored `12.75`. Editing it to `37.5` and clicking `Export` opened the dialog on the first click, and the downloaded Tendering JSON contained `37.5`. `New project` and `Project details` also opened on the first click after editing. `Costs`, `Preview` and `Source` continued to show the committed value.

A complete project-switch check entered `37.5`, opened `New project`, created a separate project, then returned to Lakeside Pavilion through `Projects`. The original project retained `37.5`. This staged retest does not verify the currently deployed site or tab closure recovery.
