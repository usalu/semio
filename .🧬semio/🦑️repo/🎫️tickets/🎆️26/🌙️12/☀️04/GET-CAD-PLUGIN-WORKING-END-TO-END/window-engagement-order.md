# Window engagement action ordering

The renderer's active window search choices now use the same gesture barrier as typed changes, submission, repeat, and cancellation. The compact tool-value button follows the same ordering while an engagement is active. CAD sends both types of action through `engagementPossibleSelect`. Idle search and option selections still dispatch immediately. A compact value still reveals the active input after it dispatches the choice.

The regression uses a real registered gesture lane and a neutral fixture. It holds a pointer release open, selects a value through each mapped route, and checks when dispatch reaches the simulated step. Both active routes reached the previous step before the change, while both idle routes dispatched immediately as expected. The focused renderer suite passed seven tests in repo run `20261226T163809043Z-63836-eqnd9a`.

The product's current gesture lane registration was found in the Canvas2d host. The test establishes the shared mapper's ordering with a registered lane. The separate CAD 3D physical-key behavior was not verified here.
