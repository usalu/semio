# Core Retry Receipt

The browser network observer previously recorded a response error before its status for cached, service-worker or foreign-origin responses. The receipt verifier intentionally ignores non-200 attempts, so an errored HTTP 200 without its status could be hidden by a later direct 200. This affected both official and connected receipt joins.

The observer now records the HTTP status before checking direct delivery. Language-neutral retry vectors cover all three rejected 200s and a permitted 503 retry. The mocked network test independently checks the recorded receipts using SQLite. The new test failed on the old observer and passes with the fix; the network and receipt suites pass four tests and 80 assertions.
