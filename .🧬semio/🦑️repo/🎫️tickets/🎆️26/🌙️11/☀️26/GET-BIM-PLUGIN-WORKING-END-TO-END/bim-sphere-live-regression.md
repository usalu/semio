# Live sphere and analytic regression

The live `🌐️sphere/cavities.ts` now supplies the previously missing import used by analytic section routing. The placed-solid producer emits the corresponding `sphereCavities` shape, and the analytic routing test imports successfully.

A ticket-local focused test exercises a two-shell section, checks the resulting annular area, and refuses an uncorroborated or open shell: 2 tests and 6 assertions passed. Existing sphere, polyhedron/analytic routing and cone tests passed 11 tests and 683 assertions. Existing sphere-cut cavity and placed-solid suites passed 16 tests, including offset, concentric and multiple cavities.

No sphere-specific import or runtime blocker appeared in these checks. These tests are not a full TypeScript compilation or browser release build.
