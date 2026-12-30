# Short offline edit and recovery

Real Chrome loaded the historical proof in separate en-GB and de-CH browser contexts, disabled the connection through Playwright, and checked that the browser reported offline. A keyboard rename then updated the same Space row, graph outline and adjacency label while disconnected. After restoring the connection, the saved document reopened with the same values. Both locales passed under `20261228T051904496Z-36794-up6641`.

The production gate now performs its register rename under a short network interruption, requires live projections and the save indication during that interruption, restores the browser connection, and reopens the edited document before the remaining workbench steps. It tolerates only the expected browser transport error while explicitly offline. Application page errors remain fatal. Both gate entry points bundled under `20261228T052036215Z-40513-mp2ldv`; the current packed site still has to execute them.
