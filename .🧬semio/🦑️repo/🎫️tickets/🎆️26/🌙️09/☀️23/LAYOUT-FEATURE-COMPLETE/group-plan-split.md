# Plugin group planning

Restored the live lifecycle caller contract by splitting group load and unload planning. Loading resolves required dependency closure; unloading considers only resident removable edges and thus can retire a plugin with an absent prerequisite, while preserving protected and externally required dependencies. Cyclic resident candidates remain blocked.

Both neutral test suites passed, including Graphlib independent ordering and cycle checks: 18 tests, 33 assertions, run 20261226T231412004Z-28859-ymhsc1.
