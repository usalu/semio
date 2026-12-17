# Green Adoption Contract Record

Verified receipt adoption now writes its certified contract map against the restored binary digest with the shared atomic writer, including when the payload was already present. The regression initially failed with the missing source-cut record, then passed for both restore and already-present paths. Focused green suite: 12 passed, 0 failed, 48 assertions.

The verified contract record is written before payload publication. A blocked contract directory regression confirms the existing payload remains untouched and adoption directs the caller to build. Updated focused suite: 13 passed, 0 failed, 50 assertions.
