# IFC editor R329

R329 recovers an evicted or damaged offline entry after a successful same-release online navigation. The worker verifies the exact installed HTML before restoring it, and performs the cache write after responding. A different online release cannot write into the active release's entry. The next candidate tightens behavior during a release transition.

The local Pages checkout holds ten assets totaling 6,803,994 bytes. The exact manifest is `c059d554d5835ea33e843c14216777c004f8a68f82e9ae49026bf70b38392736`. The user controls commit and push.

The complete run covered 588 cases and 22,206 assertions across 335 files. A German Count scenario timed out once while waiting for the entity picker. It passed in isolation and the unchanged complete slice passed on retry. The ordinary package matched the candidate digest. Separate tests after staging covered entry recovery, stalled-origin fallback and offline language selection against the actual checkout. System WebKit recovered the deleted entry with the online origin and reopened the edited draft after origin loss. Undo returned the exact original native bytes.

| Evidence | Managed run |
| --- | --- |
| Exact regression aggregate | `20261230T080332742Z-12037-trfpdq` |
| Complete sweep and unchanged slice retry | `20261230T074614580Z-72214-e26bx2`, `20261230T075807637Z-1089-bfbmfc` |
| System WebKit recovery | `20261230T075821607Z-1684-24z1on` |
| Checkout staging and verified inventory | `20261230T080342719Z-12387-i204oc`, `20261230T080429684Z-14016-knw5hb` |
| Checkout browser cases | `20261230T080351368Z-12745-9v90d9` |

[Recovery audit](ifc-offline-online-entry-repair-audit.md)
