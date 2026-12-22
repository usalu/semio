# Fleet cache relay socket failure

The mounted Map feature dispatch `20261220T161019821Z-43879-h9oqta` accepted an offer on g1-m10, received a worker refusal, and then encountered repeated `ENOENT` errors from Bun 1.4.2's HTTP agent while the local cache relay socket was absent. The process exited before any feature test ran. Durable capture hit its 256 MiB budget. A separate g1-m02 Map panel run reached Rust compilation and failed on the now-present `semio-os-store-text-io` decoding-loan dependency in source snapshot `4e706e848a2d`. That is a separate failure.

A bounded 64-call fixture against a missing local socket reproduced the HTTP agent's `removeSocket` reconnect loop on the production Bun transport (`20261220T161206848Z-48135-vkzt0o`). The mounted test was red in `20261220T161251865Z-49976-dr4gqx`. Managed Node completed the same calls with 64 direct responses and zero uncaught errors, and a Python `socket` and `http.client` oracle matched the neutral vector in `20261220T161323011Z-51266-xsvrfj`.

The local relay transport now leaves admission to its existing application queue and gives the HTTP agent no second socket limit. The limit on concurrent requests and the bound on retained idle sockets both remain in force. Direct HTTP and HTTPS retain their agent limits. The relay continues to reuse upstream TCP connections. The regression passed in `20261220T161400881Z-52757-952q0e`. Both complete keep-alive suites passed 15 tests and 219 assertions in `20261220T161428361Z-53809-2q7uha`, including the existing 120-process connection reuse case.

The next fleet retries use the existing per-process relay opt-out while source promotion catches up. No fleet process or server was restarted to deliver this change.
