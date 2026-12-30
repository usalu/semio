# Examples selection indicator

The shared Examples dropdown already exposed `aria-selected` and a selected background, but its selected row had no non-color mark. The shared Select item now supports an opt-in decorative check indicator; the canonical Examples control opts in. The check is hidden from the accessibility tree because the option already exposes its selected state. It is rendered in the open option row rather than the trigger and follows the committed controlled value, including keyboard changes after their parent commits.

A neutral two-choice fixture, checked with Ajv, drives the actual component test. The regression failed before the indicator and passed afterward; it checks selected ARIA state, the decorative indicator, keyboard selection and the controlled rerender. The canonical selector and command-bar suites pass 23/23. No authored site, visual browser screenshot or product journey was run; layout visibility in the release build remains to be verified there.
