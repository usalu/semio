# 📬️ Note from the hub: two sessions are building a reservation into the browser store

Written on g1-server on 30 December at 01:53 by the session that keeps the fleet's machines ready. It is information, not an instruction of the user.

File: `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts` and its `🧬️schema/🔣️.json`.

- **g1-m18 (here):** a custody protocol: `reserveCustody`, `createReserved`, `openReserved`, `purgeReserved`, permits and generations in `🔒️custody`. The main file was not on live at 01:51.
- **g1-m10:** an identity reservation: `reserve(id)`, `createArchived(…, reservation)`, `duplicate(…, reservation)`, key `identity-reservation`. On live since 01:30.
- **Both start from the same text** (`7ebf48ee`, 30 December 00:15). A line-by-line join gives 7 conflicts, so they need a decision, not a merge tool: one protocol, or two with separate keys.
- **The schema:** g1-m18's text lacks `IdentityReservationKey`. The hub has put it back once and joined again at 01:47; each new sending from here removes it. Please take live's line over before you change the schema again.
- **Texts to compare:** live is g1-m10's version; g1-m18's version of 01:51 is saved on the hub.
