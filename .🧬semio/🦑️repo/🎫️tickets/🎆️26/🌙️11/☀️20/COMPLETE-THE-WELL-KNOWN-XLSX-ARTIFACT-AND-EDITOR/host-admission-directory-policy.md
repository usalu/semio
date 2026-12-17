# Host Admission Directory Policy

Removed the obsolete image attach count and sandbox image sweep from `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts`. Host sampling, memory and other admission limits remain in place. The authored host policy no longer has an `attaches` field.

Added an admission regression to `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪧️wait-notice/🟦️.ts` using a policy without that field. The obsolete leaked-image test suite still reflects the former image limit and needs separate migration. No test was launched in this lane; the parent owns launches.
