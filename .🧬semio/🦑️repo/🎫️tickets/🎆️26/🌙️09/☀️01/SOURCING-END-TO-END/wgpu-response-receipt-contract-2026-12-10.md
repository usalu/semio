# WGPU Response Receipt Contract

The schema-first server utility creates and reads a closed receipt bound to one Vite ServiceSession, variant and profile. It accepts 1–512 unique root-relative canonical percent-encoded paths (up to 2048 characters each) and lowercase SHA-256 digests, sorts rows deterministically and rejects session, variant or profile changes. Query strings, fragments, empty or dot segments, encoded separators, malformed encoding and noncanonical spellings are refused. The existing Vite session parser supplies session shape validation; holding and proving the session and collecting hashes remain caller responsibilities. The utility does not publish an endpoint or claim capture provenance.

A neutral JSON fixture covers valid and invalid paths and hashes. The three focused Bun cases passed with 32 assertions, including independent AJV validation against the receipt schema and the existing Vite session schema. No server, browser or broad build ran.
