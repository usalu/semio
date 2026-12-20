# Named Refresh Heartbeat Fixture

The named setup test formerly fixed pool.json at the current time for every case, including refreshing-but-silent. The published readiness rule vouches a ready refreshing sidecar when its replica heartbeat is inside the silence window. The fixture and Python/SQLite oracle now distinguish a stale 90-second heartbeat (silent and refused) from a fresh heartbeat (ready and admitted) for the same 90-second-old refreshing record. The test sets the heartbeat for each vector. Production eligibility and authorization were not changed.

The exact named setup test passed 38 assertions in run 20261220T063003912Z-86384-j3wxkt, including its Python/SQLite oracle. The separate live fleet attempt reached placement but reported no idle workers; this fixture result is not a mounted GIS result.

Changed files and SHA-256:
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🧪️tests/🔣️setup.json cd401bdfa9c9d8b048b7a8f8178f47fd5d98a20a72ab6e3efcca95f08d4706f3
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🧪️tests/🐍️setup.py 7962faa957ba9b2045d76e33040a2d003436534196232edc49ebf5e83b025c2c
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🧪️tests/🟦️.ts 564fc072d7a4c6bbc1b0a9be9561b36ff6c4a59309e15e6b171642a923fee58a
