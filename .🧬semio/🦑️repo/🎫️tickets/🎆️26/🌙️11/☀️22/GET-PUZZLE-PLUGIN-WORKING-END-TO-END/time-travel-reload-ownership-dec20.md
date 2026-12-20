# Expected browser reload ownership

Both the primary and peer listeners previously marked every main-frame navigation in the eight seconds after a requested reload as expected. A second reload on the author page or navigation on the peer page during that interval could escape the new invalidation gate. The neutral timing cases reproduced both mistakes under the old classification.

A requested reload now records its page and accepts one main-frame navigation within the existing time window. A peer navigation does not consume that expectation. The main and fresh-page listeners both use the same check, and a new locale clears the previous locale's expectation. The main listener retains its originating page when the scenario switches to a peer.

The repository's time-travel suites passed 55 tests across three files. The focused strict TypeScript check passed. Logs are `🗑️generated/dec20-time-travel-reload-red.log`, `🗑️generated/dec20-time-travel-reload-green.log` and `🗑️generated/dec20-time-travel-reload-typecheck.log`.
