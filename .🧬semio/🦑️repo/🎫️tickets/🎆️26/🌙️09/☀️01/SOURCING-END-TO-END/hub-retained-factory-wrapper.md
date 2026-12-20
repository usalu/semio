# Hub Retained Factory Wrapper

The Hub imported a prepared factory claim wrapper from the retained plan authority, where the factory issuer, sealer and scoped borrower already live, but the wrapper was missing. Added the wrapper parallel to the component wrapper, using the factory release plan and the existing retained overlay, actual Cargo batch, factory issuance, sealing and scoped borrowing.

The real module import succeeds and a regression checks that an unissued caller is rejected. The wrapper import, factory issuer and Hub factory claim tests passed: 4 tests and 99 assertions. No Cargo build was run.
