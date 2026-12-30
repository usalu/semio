# Fleet admission recheck

`repo fleet why-not-ready g1-m21` now reports setup ready and registered, a change from unverified setup. Fresh host and scheduler telemetry still reports execution refusing with `headroom=false`, one queued request, 4892 MB available memory and 111.49 GB disk free. Readiness alone therefore does not establish current admission for the requested native producer. Local admission headroom sampled at −6151 MB with 11.14 GB free disk at hard pressure. No build was dispatched.
