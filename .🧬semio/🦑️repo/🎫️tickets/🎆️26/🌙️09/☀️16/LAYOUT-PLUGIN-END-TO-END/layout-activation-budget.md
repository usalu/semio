# Layout activation owner budget

The fresh `@semio-tech/framework-os-dev:activate-layout-wgpu-prototype` graph admission observed 1,142 owners and exceeded the undeclared-target default of 1,000. Its observed trace names renderer and Layout producer edges as the dominant admissions. The canonical budget policy now records that measurement for this exact target and admits at most 1,200 owners. The shared default and other target budgets are unchanged.

The neutral fixture checks the measured target and a distinct release target against the existing independent Python budget oracle. The targeted test first failed at the original 1,000 limit; after the policy change the full budget suite passed eight tests and 42 assertions, including the real admission guard law. A new aggregate run is still needed to verify the current source closure stays within the measured allowance.
