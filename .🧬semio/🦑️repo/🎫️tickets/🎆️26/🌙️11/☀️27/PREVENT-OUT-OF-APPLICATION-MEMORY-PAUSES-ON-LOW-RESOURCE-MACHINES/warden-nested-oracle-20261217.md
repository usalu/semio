# Warden Nested Grant Oracle

The containment fixture expected unrelated nested reservations to receive unused ancestor credit. Current Warden semantics keep independently booked grants independent, while a live, descendant-linked supplementary growth shares the named ancestor's reservation and contributes to the ancestor's measured tree. The independent Python oracle and two neutral fixture cases now reflect those semantics; the separate linked growth tests were preserved.

The pinned Bun directly ran containment, nested-grants and growth: 20 passed, 0 failed, 110 assertions. No service operation or full build was run. This does not independently establish the full `nestedIn` lease safety contract, which is not represented by the Warden grant type.
