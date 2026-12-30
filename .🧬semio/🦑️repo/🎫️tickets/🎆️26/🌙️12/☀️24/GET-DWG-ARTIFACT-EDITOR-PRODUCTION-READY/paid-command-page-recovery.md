# Paid command-page source recovery

The expanded preflight in `20261227T073336313Z-14070-k868qj` caught missing paid-birth and owned-page modules in command ingress. The live parent files have exactly the additional module mounts relative to the byte-verified versions on g1-m08, g1-m10 and g1-m15 at inspection. The g1-server parents matched the live versions. All four peers lacked both mounted source files at that point. The ingress unit tests do call the additional paid APIs, so the older parents do not supply the required behavior.

The paid-birth module was added with an exclusive create. It quotes the output slot and all writes to one fixed 4,096-byte backing, admits both ownership and original work, and records the allocation marker around one fallible exact-layout allocation. On insufficient capacity or work it leaves the destination empty. A completed page retains the copied prefix and canonical zero padding with its physical capacity receipt.

The installed Rust grammar parsed the production module successfully in `20261227T074410501Z-60914-a03ic6`. The repository's authored native test checks insufficient capacity, insufficient work, allocation refusal, physical bytes, pointer-preserving capture and seal, and funded retirement. After recovering the neighboring owned-page source, Cargo requested about 2.1 GB and the test was withdrawn while it waited for capacity. The syntax check does not exercise those runtime assertions.

The current working source uses the existing effect funding method for the combined capacity and work quote. This also applies the effect's authorized work-debt rule. The ongoing descriptor build holds the preceding source snapshot and its no-overdraft funding check.
