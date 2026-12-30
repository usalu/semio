# Component cache audit

`repo cache status --json --tasks` returned Nx task cache unavailable, zero entries, at `.cache/b/r/m/nx/artifacts`. `repo fleet status --json --section=cas` failed: the checkout CAS status policy differs from the native one. Neither structured query supplied a component locator or provenance. No channel-27 component or current descriptor was established by these queries; the existing channel-25 descriptor is not suitable. No build or fleet change was attempted.
