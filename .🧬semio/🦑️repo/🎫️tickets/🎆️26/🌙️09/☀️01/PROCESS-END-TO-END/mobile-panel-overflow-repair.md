# Mobile panel tab overflow

The real Chromium regression `20261228T090000823Z-3169-re4ox8` exposed 24 px arrow hit targets and 160 px paging at 224 px viewport, exceeding the permitted unobscured 136 px. Mobile tab buttons also lacked a minimum width.

The mobile PanelTabBar frame now supplies the existing `--layout-touch-min` as its arrow clearance; mobile arrows use the same width, and mobile tab buttons have minimum width and height from that token. The existing row paging and focus reveal read the shared clearance, so paging accounts for both mobile arrows. Other variants keep their prior 2rem clearance and 24px arrow. Existing labels, focus handling and reduced-motion behavior were preserved. The existing mobile-overflow browser test is registered beside the Layout component test in the owning ui-react Vitest config.

A first rerun `20261228T090241437Z-11201-d4x6ab` was blocked during bundling by an unrelated missing ContextMenu export, subsequently restored by its owner. Chromium rerun `20261228T090331188Z-13479-42vyez` passed the test. After registration, the actual owner config rerun `20261228T090416102Z-15694-d5ia1k` passed, covering both locales, responsive widths, touch targets, paging, keyboard selection and reduced motion. Existing PanelTabBar component and shared-border regressions passed 18 tests in `20261228T090447100Z-17125-e2oysm`. No full build was run.
