# Preview Declaration Census

This reads the checked-in component descriptors named by the 75-owner component roster. It deduplicates action and command declarations by app and ID. Counts describe authored declarations, including entries unavailable to an agent, and provide context for the shared no-preview behavior.

| Preview mode | Action kind | Declarations |
| --- | --- | ---: |
| diff | mutation | 2372 |
| none | clipboard | 618 |
| none | history | 3191 |
| none | interaction | 1224 |
| none | shell | 1113 |
| none | view | 1496 |

All 2,372 mutation declarations use a diff preview. The no-preview declarations cover clipboard, history, interaction, shell, and view actions.

0 roster entries were missing a checked-in descriptor at the expected source path.
