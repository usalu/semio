# Shortcut dialog focus restoration

The shortcut sheet focuses its close button when opened, but its host previously focused the canvas on every dismissal. A keyboard user opening it from the help button therefore lost the original toolbar position. Mounted red run 20261227T132900249Z-29548-jjuldo reproduced the focus moving to the canvas after Escape.

The host records the active element within its own canvas at open time and restores it on close when it is still connected and can receive focus; otherwise it focuses the canvas. The schema-validated neutral cases cover help-button and canvas opening, Escape and close-button dismissal, and a disabled opener. AJV independently validates the expected opener/fallback relationship. The focused renderer suite passed 43 of 43 in run 20261227T133002114Z-32270-xursh4. These are JSDOM results; real browser keyboard order, assistive technology and modal isolation have not been tested. No Rust, release pipeline, capture or service was changed.

The required `keyboard-only` release journey now opens the shortcuts from the canvas and from its button, verifies reverse Tab remains in the dialog, and verifies restoration to the exact opener on Escape or activation of Close. Node parsed the changed journey in `20261227T133151320Z-36429-vr8k05`. The current release-browser revision is `d4c21e589de046e46c20f0ab94d5346a463684c0eab156bbc0501e7f59b13553`, with all 75 required journeys present in `20261227T133151320Z-36430-49y9oy`. The new assertions await the exact release browser run.

## Active document ownership

The open shortcut sheet and its focus opener now share the canvas owner's scope. Document or controller replacement closes the old sheet, and the current canvas can independently open a fresh sheet. The help button exposes the expanded state, and an old close callback cannot restore focus in the replacement owner. Both mounted fixture cases showed the old modal still open in 20261228T072647360Z-74983-9i7urz. The complete mounted suite passed 227 cases in 20261228T072716291Z-77987-1z55zf, including existing active keyboard and explicit close focus tests.
