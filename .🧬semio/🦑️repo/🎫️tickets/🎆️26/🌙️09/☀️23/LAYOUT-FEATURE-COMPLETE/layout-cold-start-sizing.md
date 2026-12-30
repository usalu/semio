# Layout cold-start transfer

The corrected package's Chromium route fixture mounted its English desktop shell in 4.059 seconds and German mobile shell in 3.674 seconds. Both measurements disable native canvas painting. They include the browser guest startup. They measure a worker-local fixture with no public network conditions. Run `20261228T143456949Z-40645-kqzicx`.

The desktop browser context advertised 47,221,995 response bytes. The compressed Layout core accounted for 34,113,287 bytes and the largest React chunk for 7,597,242 bytes. Together they account for about 88 percent of those advertised bytes. The counters include worker responses and repeated requests. The browser's page timing excluded some of those requests.

The optimized core contains 150,696,855 bytes before compression. Of those, 137,610,704 are in its code section and 11,859,608 are in its data section. It declares 347,824 functions. The measurements come from the emitted core in `20261228T144545217Z-69477-n8rdnj`. They place the main size constraint in linked executable code. Font and image asset reductions alone cannot make the current cold startup small.
