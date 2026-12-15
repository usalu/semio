# Scoped Python Provisioning Availability

Repo's provisioning gate and captured dependency command previously checked the framework default checkout-relative Python path. The Python producer uses environment-aware Dependencies and Tools partition roots instead, so a valid scoped locked interpreter appeared absent. The captured `ensure` and `sync --all` checks had the same mismatch.

A shared Repo helper now computes the interpreter from the same canonical roots and exact workspace manifest and lock as the producer. The gate and both captured checks use it; JS availability, dependency stamps, issuance and captured-source lock verification remain unchanged. Missing files and changed lock still require synchronization; an invalid state declaration is not converted into readiness.

A direct scoped test against the actual selected partition passed 1 test / 5 assertions with an independent SQLite existence oracle. The retained portable fixture exercises missing, present and changed-lock cases in ticket-generated scratch and passes 1 test / 4 assertions. Both source owners pass `repo limits` (10 files, 2 compile units). No dependency provisioning or build was launched.
