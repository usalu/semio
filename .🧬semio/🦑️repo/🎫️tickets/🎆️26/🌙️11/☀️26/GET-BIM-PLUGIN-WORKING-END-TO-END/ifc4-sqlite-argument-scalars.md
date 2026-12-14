# IFC4 SQLite Argument Scalars

Private delta 2ba488019427c5c896b6a8905f32d37961770d40b5815911537d58f16a380e4c follows the string owner. It binds the claimed argument, validates SQL unset, derived and integer payload shape, checks that the value has no aggregate or typed children, claims it once, and publishes with retry-safe replay. References are explicitly refused until a paid complete target-identity proof is available.

The IfcOpenShell and SQLite oracle verify-ifc4-sqlite-argument-scalars.py passed for an actual IFC unset and IfcInteger(-7), and checked the three SQL cell shapes. Derived IFC semantics were not independently exercised. The Rust fixture covers denial, retry, altered output and malformed cells but was syntax-checked only. The decoder remains unregistered.
