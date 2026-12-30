# Mobile pages

Introduction, identity, settings, assignments and the privacy notice on phones. All new rules are in `👋️onboarding` under the phone query; desktop and tablet keep their form.

## Decisions

- Introduction: on upright phones the progress has its own line above Back/Next of equal width; logos and Skip share a row above a full-width title; long button labels wrap below 480 px. The welcome card is centred and at most 44rem wide between the bands.
- Identity: full height comes from the shell's wide-dialog rule. `🪪️identity/⌨️keyboard` publishes `--course-keyboard-top/bottom` from `visualViewport` (iOS lays the keyboard over the layout viewport). The field stands under its label, 3rem high, at least 16 px.
- Settings: `🎛️preferences/🍱️columns` measures the widest label with its icon and takes the most columns that divide the options (4 -> 4/2/1, 3 -> 3/1, 2 -> 2/1), again on resize and late fonts. The label/control stacking already happens below 768 px (`SettingRow`), no change.
- Assignments: the tile carries a full-width primary download in its body on a phone instead of the footer chip; on the page every action is a full-width row and download is primary. `.course-link[data-variant="primary"]` has no fill anywhere else; only the assignment actions are filled here.
- Privacy notice: on phones plain underlined links instead of a framed row; wider screens unchanged.
- `.course-viewer` (`🏠️chrome-and-home`): `75dvh`, minimum `min(24rem, 70dvh)`.

## Left for others

- `🏠️chrome-and-home` still holds the 2-column rule with a spanning first cell for `.course-setting-choice`; it is now only the fallback before the first measurement.

## Not seen in the browser

The dev server on :6061 was down for the whole session; nothing here was looked at in a browser. No test ran locally (no capacity); the coordinator runs the suites on the fleet: phone-pages, identity-step, first-view, privacy-notice, controls, device-choice, journey-and-tabs, home-text-and-viewport, translation-completeness, stylesheet-tree.
