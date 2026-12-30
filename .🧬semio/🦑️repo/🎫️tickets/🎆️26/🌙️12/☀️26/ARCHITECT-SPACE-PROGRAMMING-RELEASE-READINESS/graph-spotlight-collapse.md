# Graph spotlight collapse selection

After keyboard navigation to a lower catalogue option, collapsing the suggestion list left that hidden option active. `aria-activedescendant` then pointed to an unmounted element, the ghost preview used the hidden item, and Enter committed it although only the first option was visible. Collapsing now resets the active index to the first option while retaining the existing item and action identities.

The language-neutral fixture includes distinct exact item identities and English/German-labelled catalogue content. The actual React/jsdom test uses Testing Library's role queries to check the visible option, active descendant, preview and Enter dispatch. It reproduced the wrong descendant before the fix (`20261229T213821349Z-30405-vruwv6`) and the full focused spotlight suite passed 11 tests after it (`20261229T213839267Z-31276-jv713e`). No native build or browser launch was performed.
