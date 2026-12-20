# Retained Hub Session Recovery

The live Hub development owner lacked `withRetainedSession`. Its prior implementation was recovered from the replica-lost copy after comparison with the live owner. The current snapshot option `omitGeneratedOutputs` was retained. The restored owner scopes the callback inside the ready Hub receipt and private broker, binds it to the retained publication, checks the publication again after the callback, and settles the Hub on completion or failure.

A regression checks the actual class prototype and missing-consumer refusal. The Hub session and Process stage suites passed 18 tests and 144 assertions. A fresh source cut and live matrix execution are required to establish runtime completion.
