# BIM drag speed coverage

The speed action now performs eight separately pressed and released moves of the same wall, alternating the starting and ending screen positions and returning to the starting position. Only the first move records eight preview samples; the existing two extra wall draws remain unchanged. The proof requires eight commit observations for each of the plan and world surfaces and rejects one or seven observations. A failed operation after pressing releases the mouse, and invalid or non-finite paths are refused before input.

The real mouse-action adapter was exercised with synthetic page input and measurement callbacks, including press failure cleanup and exact observation surfaces. The focused editor and proof suite passed 22 tests and 141 assertions; the broader run including the Pages speed process fixtures passed 26 tests and 167 assertions. An independent SQLite oracle checked the language-neutral vector for eight bounded alternating commits and preview positions. These are synthetic checks; no browser or actual wall movement was run, so real selection and snapping behavior still needs browser verification.

The speed source SHA-256 is `ab88148ffa9a147b3ef9db5b412897647d245fd65cd3fd84a0184e661264093c`; the proof source SHA-256 is `e1e1b1fabcbf5ccd346a5df0f1ddff6a969b90f31df71a3d799f606784f75866`. Any sealed speed suite must bind these updated sources.
