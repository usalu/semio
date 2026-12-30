# Shared panel and window-search keyboard repair

The Panel passes its real root ref to the keyboard-open hook and relies on that hook’s registered Escape listener. It no longer assigns the hook’s void return to a React key handler.

Window-search lookup now scopes to the target’s active window, and otherwise uses the uniquely active or focused window. Printable routing, draft updates, Space, Escape and engagement keys use that same owner. Canvas checks that the original target and search field belong to its mode, then captures the root, field and focused element before scheduling focus. The microtask only focuses while all three still belong to the same current mode and the field remains active; another focus, a replaced field, an inactive window or a retired mode is left alone.

The standalone jsdom/Testing Library suite was red before the search fix and now passes five tests across two files. It imports the actual Canvas state module and exercises a real Panel keyboard open and Escape, concurrent editors, unrelated typing, Space/Escape/engagement ownership, and deferred focus under changed ownership. The pre-existing WindowSearch and Panel component suites could not start because their referenced JSON fixture files are absent in this shared checkout. No global build or typecheck was run.
