# FEM keyboard language selection

Both retained React FEM editor previews reproduced the same keyboard failure in Chromium. A user could Tab to Settings and Language and open the list with Enter. The focused DOM element remained the English combobox, while the visible listbox retained English as its active descendant through four Arrow Down presses. The check reached Settings after 23 and 31 Tab presses and Language after 80 and 103 in the measured 2D and 3D sessions.

The shared Select attempted to transfer focus during its first layout pass, while its unmeasured listbox was hidden. The listbox handles option navigation on its own key events. A separate component regression reproduced the same focused element by applying the browser rule that attempts to focus hidden elements do not take effect. Its language-independent appearance fixture requires a keyboard commit and a return to the trigger. The shared Select now schedules the transfer when placement has made the listbox visible and avoids using geometry changes as focus triggers.

All 16 Select component tests passed with the registered UI test environment, including the keyboard regression, focus restoration, dismissal, pointer and touch behavior. The previous narrow config lacked the project's ResizeObserver and PointerEvent setup. The application preview uses the retained FEM component. The separate current component build and its publication tests are independent.

Chromium replay exited zero in both dimensions. On Enter, focus moved to the visible listbox with English active. A single Arrow Down updated its active descendant to German; Enter then exposed Einstellungen and Sprache and removed the English Language combobox. Neither browser reported a page error. The verified routes were the running 2D and 3D editors on ports 6248 and 6249.

The same keyboard-only workflow passed in both freshly linked editor previews on ports 6284 and 6285. Focus moved into the listbox, one Arrow Down activated German, and Enter exposed Einstellungen and Sprache. Both runs ended with zero fatal browser errors.
