# Procedural preview mixed-pointer orbit

The 3D card now accepts a new orbit pointer only while its drag slot is vacant. Mouse, touch and pen can each report a primary pointer, so checking primary alone allowed a second pointer type to overwrite the active orbit. The existing matching release, cancellation and lost-capture handling still retires the captured pointer. Any later eligible pointer can start a new orbit.

Two language-neutral mixed-pointer event sequences reproduced wrong final angles of 70 and 45 degrees instead of 25, while the three existing release, foreign release and cancellation cases stayed green (`20261228T150307047Z-63988-tawold`). After the guard, JSDOM and the React owner passed all five sequences (`20261228T150341268Z-65595-a6rew3`). An independent recursive SQLite calculation reproduced all five expected angles (`20261228T150341265Z-65594-fwy162`). These are source event-sequence results. The installed preview still predates this change.
