# EN 1998 and EN 1999 catalogue overviews

The [European Commission JRC EN 1998 part list](https://eurocodes.jrc.ec.europa.eu/EN-Eurocodes/eurocode-8-design-structures-earthquake-resistance) and [EN 1999 part list](https://eurocodes.jrc.ec.europa.eu/EN-Eurocodes/eurocode-9-design-aluminium-structures?page=1) give the first-generation part scopes. Their names alone do not assign each trace item.

EN 1998 is presented as workflows: seismic actions and buildings, geotechnics, bridges, assessment and retrofitting, silos/tanks/pipelines, and towers/masts/chimneys. GE-01 cites parts 1 and 5, and BR-11 cites parts 2 and 5; these appear in both relevant workflows. Each workflow is not asserted to be an exclusive part. Accurate part-level coverage requires explicit edition-specific per-item provision membership, including multiple parts and aggregated provisions such as SEI-54.

EN 1999 uses the five JRC part scopes. The explicit membership puts A-80 in general structural rules and A-81 in structural fire design, despite their location after the shell rows in the source trace. No trace rows are removed. Hosted catalogue windows are passed through to permit windowing on both editors.

Focused catalogue tests check the cross-workflow memberships and the two late aluminium rows. Generated twins and schema are checked separately using the generator and third-party AJV validator.

## EN 1992 and EN 1993

Both overviews contain 13 subject workflows and preserve the original trace rows and reference tables. EN 1992 explicitly places BR-09 and LQ-08 with bridge and liquid-retaining work. EN 1993 includes V-609 (advanced fire methods not modelled) and V-901 in fire; V-304 appears in both stainless and fire workflows. Titles describe workflows rather than implying exclusive normative part memberships. EN 1992 reuses one hosted TreeWindows for the catalogue and case browser; EN 1993 now uses its hosted window.

AJV schema validation and an independent membership-union check passed for all four overviews: EN 1992 160 IDs, EN 1993 181, EN 1998 80, EN 1999 42. The generator reproduced each checked-in Rust twin exactly. Focused native tests were requested through repo test-file; the fleet edit-health gate is waiting on unrelated concurrent edits.

EN 1998/1999 native test-file stopped before tests with `stale-binary-contract`: the installed repo binary does not match the checkout capacity policy. Automatic reinstall was already in progress. That tool reported refreshing and writing back both artifact Cargo.lock files. EN 1992/1993 test-file is still capturing its snapshot.
