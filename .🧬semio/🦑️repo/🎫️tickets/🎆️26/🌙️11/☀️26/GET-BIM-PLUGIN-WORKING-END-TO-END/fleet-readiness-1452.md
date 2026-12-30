# Fleet readiness at 14:52

One bounded read-only sample: Linux g1-m04 and Windows g1-m05 remain offline/stale. Compared with 13:42, g1-server execution is now idle (zero running and queued) but the host remains busy: CPU 94.8%, load 48.4, and 13656 MB available. Global fleet why-not-ready returned that the fleet store could not be read, so no enrolled source-exact worker was established. No remote probe, dispatch, or provisioning was attempted.
