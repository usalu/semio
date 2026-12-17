# Prepared Serial Growth Export

The 86dd retained launcher repeatedly failed while loading the **live** `📸️prepared/serial-growth.ts`: its caller imported `preparedIndependentSerialGrowthV1`, but the module did not export it. The retry diagnostic described a possible concurrent edit, but the inspected live module consistently lacked the export. This does not modify the immutable 86dd product cut.

The live serial-growth policy now contains an explicit empty `independentVariants` roster, and the missing export admits independent selection only when the existing serial compiler policy and a separately declared matching variant both hold. No current variant is declared independent, so the existing PDF grouped-boot behavior is retained. The held selection authority remains responsible for validating each requested independent component closure when a future policy declares one.

The language-neutral `independent-serial.json` fixture and a focused test use strict AJV and an independent SQLite selection expression. They were written before the implementation. Managed runs `20261216T121601410Z-26305-aty4rx` and `20261216T121654546Z-29381-b54zka` were canceled before tests executed because the tool owner started repeated large source promotions while the official build was active. Neither is a test verdict. An actual managed rerun and the active launcher's eventual result remain required.

Managed run `20261216T150629442Z-13409-6l9vmu` passed the new independent predicate test but found the existing serial fixture missing its newly required `split` fields. The fixture now states the expected false values, and the SQLite oracle matches the policy's structured variant rows. Both serial tests passed in managed run `20261216T150838049Z-17477-owi4kw`.
