# Keyboard text placement ownership

With Draw's text utility selected, Enter or Space before the keyboard cursor exists does not emit a canvas pointer press. Type-ahead formerly opened on the keyup anyway, taking focus while no text editor had been requested. The mounted cursor and type-ahead integration failed both Enter and Space cases in run `20261230T092356773Z-57331-5nbnda`.

The cursor now reports a real keyboard pointer release to type-ahead, which opens on the corresponding keyup only while text placement is armed. This retains Enter placement and the two-step Space press and release, and still suppresses Space-pan. Neutral `keyboard-placement.json` cases are independently checked with SQLite. The three registered type-ahead, keyboard cursor and drawing surface suites passed 98/98 in `20261230T092522378Z-53245-88yafo`. No browser or native guest was run.
