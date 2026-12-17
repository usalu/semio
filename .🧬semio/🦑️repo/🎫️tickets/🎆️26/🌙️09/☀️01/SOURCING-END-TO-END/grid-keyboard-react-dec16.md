# React Grid Keyboard Selection

The corrected live Grid probe selected and cleared a row, focused the actual `window:sourcing-grid` surface and found Home plus Enter left selection empty. The shared React World3d host only handled its context-menu keyboard chord, while its existing mounted component tests and shared cross-renderer fixture already expected grid keyboard navigation.

React now derives ordered distinct selectable interaction targets, moves a bounded focus cursor with Home, End and arrow keys, and uses Enter or Space to dispatch the existing domain selection intent with the existing merge-mode mapping. Nested controls and noninteractive selection do not trigger this behavior. An accessible live label reports the focused item and ordinal. Only the canonical id and granularity cross the action wire.

The existing language-neutral grid sequence and a SQLite target-order oracle were red before the helper was added and pass afterward: one lightweight test, eleven assertions. The declared World3dHost component suite timed out awaiting repo admission, with no test verdict; TypeScript compilation is pending. The corrected live EN Grid journey passed pointer selection and Home/Enter followed by End/Space, with distinct selections and Preview following (run `20261216T004747343Z-40981-hmtyqm`); its pre-fix counterpart failed on Home/Enter. No native component producer was started.

The mounted World3dHost component file later passed all 26 Vitest cases under jsdom (run `20261216T010136528Z-83439-v5exxt`). jsdom logged its expected Canvas getContext limitation during terrain setup. The managed Chromium probe supplied the actual canvas and Preview behavior.
