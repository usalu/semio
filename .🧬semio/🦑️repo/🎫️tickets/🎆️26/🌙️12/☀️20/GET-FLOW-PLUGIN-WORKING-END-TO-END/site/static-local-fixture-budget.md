# Static-local site fixture budgets

The two static-local publication tests inherited the general site fixture's 100000-byte budget, while the existing static-local fixture declares 1048576 bytes for its additional browser routes. Their planned outputs were 142930 and 137549 bytes, respectively; the publisher correctly rejected them. The real Flow declaration remains 300000000 bytes and explicitly declares flow, surface, editor and graph.

Both tests now read budgetBytes from the authored static-local fixture for their own declarations. The production publisher, host limits, Flow declaration and receipt checks were not changed. The full site suite passed 42 tests (20261228T043646626Z-52770-52mv2q), including exact-byte promotion and host-budget rejection.
