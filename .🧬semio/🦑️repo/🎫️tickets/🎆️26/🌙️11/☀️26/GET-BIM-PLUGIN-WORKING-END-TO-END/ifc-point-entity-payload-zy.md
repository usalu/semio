# IFC Cartesian point entity payload scratch ZY

ZY is an isolated successor of zd-ifc. Its horizontal preimage is YZ SHA-256 e8f058490e51d020ede933cc5bfcc3c221f710f7227b0a0cc8eb45008bbbc924; its postimage is ed3c7f4ab4bf50b015371d47c4aba7aae157e7d0e154cf32ba7b44ac8c6024f4. The specified composite base is 25c24103144a122ff613ca7edc29faee4e81a7c4243eeeb4281761e3c411a3a8.

The original flat-slab point owner now assembles the actual Part21 entity payload in warm shape: an owned IFCCARTESIANPOINT name and a one-element argument Vec containing a two-real coordinate list. It retains and budgets each actual Vec backing, records physical capacities and error receipts, and moves already-funded decimals and name only under charged turns. Incomplete inputs cannot start the assembly; proof, read, operation, generation and parent are rechecked. Only the complete nested payload can be borrowed through the source-checked accessor. Partial or complete nested owners retire via ControlledRetirement under the source loan.

The staged unit regression checks that denied capacity preserves all original inputs, completes the nested assembly, compares it with the warm point writer representation, and retires the actual aggregate. The test does not exercise the full issued owner, intermediate cancellation, allocator excess or IFC graph handoff. No Cargo, compiler, syntax check, language-neutral fixture or third-party Part21 validation ran.

This is the entity payload, not a Part21Instance: the next graph owner must provide the authentic builder ID, funded row backing and deduplication, then move the payload without exposing an arbitrary caller-supplied ID. No IFC root or export gate changed.
