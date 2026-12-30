# Retained field association

The field-association snapshots omit input bindings. `JSON.stringify(undefined)` returned undefined as the draft scope; on the initial render, `held.current?.scope === scope` evaluated true even though the retained state was null, and the next expression accessed its lifetime. A null guard prevents that invalid access. Unbound controls now use their node keys as distinct draft identities, while authored draft targets and bindings use tagged identities.

The existing language-neutral field fixture and English/German accessible-name cases now also exercise two independent unbound number fields, their values, and disabled state. The existing dom-accessibility-api description oracle and Testing Library role/name queries remain in use.

- Before fix: focused association cases failed 2/2 with the null lifetime error (run 20261227T034337252Z-59851-a8digv).
- After fix: focused association cases passed 2/2 (run 20261227T034443313Z-11940-lv97km).
- Editable-controls suite: 138 passed; two separately owned spreadsheet completion cases failed expecting `=SUM(` and receiving `=SUBTOTAL(` (run 20261227T034459393Z-24221-54jws5).
