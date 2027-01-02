# Document ownership for held file drops

The shell previously waited for a loading state to clear and then hit-tested the current screen. A different saved document or a newer document choice could replace the one for which the drop was made. The shell's existing deferred-delivery gate could also accept the drop after the replacement.

The drop now captures the current document choice, the original switch signal and the first known saved-document opening ID. Completing that same choice keeps it eligible. A replacement opening, changed choice or cancelled originating switch retires it. The renderer rechecks the same captured owner immediately before deferred delivery and uses the existing localized not-opened notice. Teardown passes the existing shell lifetime signal to the wait, so the next progress poll retires a drop from the removed shell.

The neutral fixture covers a replacement saved-document opening, a newer choice between polls and an initially unknown document. All three incorrectly returned after-wait under the former code in `20270101T053429425Z-66826-izv847`. SQLite independently verified the identity sequences in `20270101T053638454Z-71738-hnl1mi`. The real renderer drop listener, opening gate and document-switch owners proved normal completion delivers A's file and a replacement C does not receive B's queued file. The 26 mounted tests passed in `20270101T053620046Z-70969-rll5nk`. All affected TypeScript source parsed in `20270101T053638454Z-71739-1xwhkn`. The current Energy and site-publisher source-cut check passed in `20270101T053702264Z-72681-c4o6t3`.

The regression exercises real renderer source with JSDOM events. A full browser import in the BEM release candidate still needs verification.
