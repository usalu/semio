# Localized document-service refusals

The ShellHost effect handler imports a renderer for expected document-service refusals. Its source file was missing in the live workspace. The restored catalog covers the six worker opening outcomes and the ShellHost's six service lookup, authorization, confirmation and transport refusal reasons. It uses the ShellHost's existing locale selector, including English and German together for an unknown language tag. Cancellation from owner retirement and unexpected errors stay on the existing diagnostic path.

The neutral contract is recorded in [service-refusal.schema.json](service-refusal.schema.json) and [service-refusal.json](service-refusal.json). The focused test reproduced the missing import in repo run `20261228T071118199Z-75599-8rqhef`. After the repair, two tests and 81 assertions passed in `20261228T071133337Z-76244-b3zw8o`. AJV validated the contract and an independent SQLite lookup reproduced every string for six locales. The second test exercised cancelled, unexpected and prototype-like errors as well as raw strings and forged error-like objects.

This verifies the renderer boundary. Full deployment and interactive service admission require the assembled browser release.

The actual ShellHost executor now has a service-refusal test alongside its existing effect tests. It exercises a live German notice with the diagnostic code kept separate, retirement while the operation is in flight, and propagation of an unexpected error. Four product suites passed all 20 tests (`20261228T072315663Z-49582-5ohhsb`).
