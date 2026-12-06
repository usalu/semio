# Descriptor Prerequisite Diagnosis

The capability preflight passes five existing arguments followed by a conditional retained release request. The earlier test expected a closing parenthesis immediately after the fifth argument, so it rejected the valid six-argument call.

The test now finds the call with the TypeScript AST, checks its position after store acquisition, and checks all six arguments, including the retained request and undefined fallback. No production code was changed.

The focused repo test-file passed all eight tests and 124 assertions. Its runner confirmed that all 2,402 inputs remained unchanged on the live tree. The remote request upload timed out; the existing run waited for capacity and passed locally.
