# 🚀️ Release build, 24 December 2026

Placed in the deployment repository, uncommitted: 26 files added, 24 removed, 3 changed. Identical to the build that passed `siteArtifactProblems`.

## Fixed on the way

- Start scripts were over the 200,000 byte budget. Split out: the dialog, the clip views, the event name shared by drag and presence, the items of the more menu. Two internal ids (`box-`, `file-`) looked like icon name prefixes and kept unused icons; they are spelled `box#` and `file:` now. A first version used `box:` and broke the border code, which splits ids at `:` (ten UI tests); that build was replaced.
- The Tree component names four `ui.host.tree*` texts that the bundle cut; they are kept now.
- Large text on phones: footer cells overlapped at 320 px and the more menu left the screen. Below 16rem of bar width the cells keep 48 px and words give way to icons.
- Pets never stood on any opened page on phones, because the focused page region counted as a keep-out. A region only the page focuses no longer does (new survey vector).
- A table row that got its cells later kept the border drawing in front of them, which shifted the cells from under their headers. It goes back to the end of the row.

## Table columns on phones

Share of the screen per column on the leaderboard with 77 rows, no sideways overflow: 320 px 19/31/23/28 %, 375 px 16/41/19/23 %, 430 px 14/49/17/20 %.

## Checks on the final code

- Unit: course 1382, site 995, pets-react 262, all passed.
- Chromium with a local course server: phone 32, pets 23, layout 4, desktop 45, all passed.
- The placed files start at their real origin with the live server blocked; no missing file, no page error.
- The live server speaks wire version 11, as the client does, and allows the site's origin.

## Not checked

- A real finger on an iPhone.
- The placed build signed in against the live server.

## Failures that were there before

The UI library's suite has 11 failures in panels, canvas, icons, tree sliders and the popover contrast (4.25 instead of 4.5 in light mode), the same with and without these changes. One of its worker processes also ended early, so 20 of 1923 tests did not run.
