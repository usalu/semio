# Browser Return Allowance Axis

The browser host shim and native parity shim now compare individual byte and string-byte return reservations to capacity bytes; collection reservations continue to use maximum items. The shared vectors exercise asymmetric grants in both directions, boundaries and all collection kinds. The browser test failed both new cases before the fix and passed all nine cases afterwards (50 assertions). Native shared vectors were not compiled or run.

This only corrects individual return-reservation axes. It does not establish aggregate ABI ownership accounting or change routing.
