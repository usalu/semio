# Native GIS smoke startup import repair

Release smoke run 20261220T211344405Z-96462-2l3cw4 failed before launching the server because the harness imported capacity-reader and image-lease classifiers and error classes absent from its current startup helper. The harness stores an untyped latest stderr line, which is not an authenticated structured refusal. Removed the orphan imports and branches; the established dependency-store typed retry remains, and unrelated failures remain terminal. No broad retry parser was introduced.

A focused test checks that each startup-helper import is actually exported. It failed before the change at 20261220T211455272Z-1017-02dsrv and passed with the two existing SQLite and bounded retry tests at 20261220T211508919Z-1652-3hfjy5. Node syntax verification passed 20261220T211518224Z-2165-ou2fuh. No server or build was launched by these checks.
