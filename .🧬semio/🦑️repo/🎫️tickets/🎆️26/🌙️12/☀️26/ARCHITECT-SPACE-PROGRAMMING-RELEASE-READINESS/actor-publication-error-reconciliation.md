# Browser actor publication error reconciliation

The current publication owner exports and throws BrowserActorPublicationError. Both the direct program dispatcher and shell action caller had concurrently switched to the nonexistent BrowserActorPublicationUnconfirmedV1 name; they now import and test the actual shared class, with no alias or semantic change.

Focused publication tests passed (20261228T203643826Z-89914-kxrbhn), including applied/rejected acknowledgments, unavailable and thrown failures, completion release and cause preservation. Scoped actor choice routing tests passed 2/2 (20261228T203655194Z-90519-xlg9cv). The actual n4 Vite and staged proof remain separate.
