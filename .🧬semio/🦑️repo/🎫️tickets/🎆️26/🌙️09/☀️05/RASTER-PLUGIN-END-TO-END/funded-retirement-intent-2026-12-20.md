# Funded Retirement Intent

The standalone intent module admits closed request, committed child allocation, receipt/stage digests, optional creator witness and roster. It reads through a bounded no-follow single-link descriptor. Prepared publication and absent transition use unique same-parent temporary files, file sync, caller-writer-serialized rename and parent sync; a terminal exact record can be removed only through the separate finish function. The mechanics do not confer cleanup authority. The caller must authenticate custody, writer, allocation and mapping on every operation.

The fixed pending name remains a refusal; incomplete unique temporary files are inert and retained. Read rejects unowned quarantine and no-intent bare absence. Absent transition and finish require both canonical and quarantine paths absent. A crash between rename and parent sync is not claimed durable until the caller retries under its existing custody.

`repo tools exec --light bun -- test ./🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/📓️intent/🟦️.test.ts` passed 1 test and 13 checks (run `20261220T090655718Z-34058-127xk9`). It uses a neutral case fixture and independent in-memory SQLite CAS oracle. Real platform integration and crash behavior are not yet exercised.
