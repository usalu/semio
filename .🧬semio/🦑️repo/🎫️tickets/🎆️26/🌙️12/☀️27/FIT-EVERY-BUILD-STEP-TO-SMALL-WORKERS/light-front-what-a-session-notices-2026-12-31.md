# 🪶️ What a session notices when the light front lands (31 December)

For the user's side. Not yet landed; the tests of this form are not all green yet.

## A (`the-light-front-is-the-only-way-stage`): nothing

The new front arrives but stays switched off. Every session is served as today. A lands in three steps; a session with the switch off is served as today in each of them. Set `SEMIO_MCP_LIGHT_FRONT=on` nowhere while the third step is on its way.

## B (`the-light-front-takes-over-stage`): every NEW session is served by the light front

Sessions that already run stay as they are until they are ended.

| Moment | What you see |
|---|---|
| Start | the server answers at once; its tools appear when the preparation is done |
| Several sessions at once | they share the work: at most two preparations one after the other, not one each. Until then their tools are not there |
| Later | the preparing part leaves 10 s after its work. A component model asked for after that starts it again (a second start was measured at about 9 s) |
| Something fails at the start | the session stays. A tool call is answered, in English and German, with why there is no server and when it is tried again. It tries by itself, with growing pauses up to 5 minutes, and at once when another session gets a good result |
| A very small disk | the server runs from the built image itself instead of private copies, as today |
| You cancel a call and close the session | unchanged by these stages: the installed `repo` program may keep the session alive for up to 10 minutes |

**Not tried:** Windows and Linux (on Windows the launcher runs the front in its own process).

**Memory, from a trial with an invented server:** after the preparing part left, front, server and launcher held 57 MB with one booking of 126 MB; before, about 220 MB used and 350 MB booked per server. **The size of the real native server behind the front has not been measured.**

## C (later): nothing

The old way of serving and the switch are removed. `SEMIO_MCP_LIGHT_FRONT` stops meaning anything.

## Way back

`repo land the-light-front-takes-over-ROLLBACK-stage`: new sessions are served as today again. One program file.
