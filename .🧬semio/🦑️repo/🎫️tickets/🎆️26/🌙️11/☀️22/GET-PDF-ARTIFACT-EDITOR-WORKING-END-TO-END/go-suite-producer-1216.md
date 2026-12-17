# Go suite producer restoration

Fleet bootstrap `20261216T213114377Z-25497-lau8q5` failed because the native planner re-exported `go::overlay::suite` and `Suite`, while the overlay owner lacked both names. The launcher suite port calls that producer after admitting a plain launcher Go module, a current checkout holder and a matching layout digest. The independent TypeScript planner remains present.

The native overlay owner now projects sorted package names and sorted source and test replacement rows from its existing bounded, cancellation-aware physical scanner. Ordinary Go files and mapped canonical files add their package owner. The existing inventory mode does not request package collection. The suite port accepts a plain launcher module with no replacement directives, so this projection need not traverse local replacement modules for that call.

The ticket structural check `go-suite-owner.test.ts` uses SQLite to check the required public shape. It failed before implementation in `20261216T215322586Z-42068-89x1fa` and passed in `20261216T215420042Z-46085-at3njj`. It does not compile or exercise the Rust scanner. A managed native Rust build and the native-versus-TypeScript suite parity test remain necessary for a runtime verdict. No background service or official build was restarted.
