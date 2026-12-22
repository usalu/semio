# Installer registry preparation

The managed Cargo registry fetch lease covers source integrity checks, optional fleet archive restoration and Cargo fetch. Its presence and an established connection cannot establish which step is active. The run advanced naturally into release Cargo at 05:46; no intervention was required.

The documented `SEMIO_FLEET_FETCH=off` switch in `fleet-fetch/🟦️.ts` disables both fleet store and remote tiers for a future invocation; `fleetCargoRegistryAroundV1` then calls its normal Cargo fetch. It does not modify signed installation checks or resource admission. Individual CAS HTTP fetches have a 60-second timeout and eight crate workers can process multiple missing pinned packages; the authenticated work-claim path has a 900-second wait policy, but readiness calls can themselves take time. These bounds do not prove which path the observed run used.
