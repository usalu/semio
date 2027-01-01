# Cancellable retained catalog export

A Block catalog download could stay in progress after cancellation if its
current-document query or stored byte provider was still outstanding. The
request passed an AbortSignal to the providers and checked it on return, but
the download and its temporary sink stayed owned until the provider settled.

The shared current-byte-file reader now awaits each document query and each
bounded byte-range read under the operation's own abort signal. Cancellation
returns the original reason immediately. The provider still receives the
signal. Ownership is rechecked at the existing read boundaries, and a late
provider result cannot advance the ZIP writer. The browser export retires the
sink if it was already opened. When cancellation occurs during the final
identity check, the complete temporary ZIP is discarded before publication.

The two initial regressions failed with a still-pending provider in
20270101T115649418Z-6626-za3zsn. The language-neutral fixture now also covers
cancellation at the final authorization check. The real Block ZIP delivery
function and current-byte reader exercised all three paths with held providers
and the downstream sink. Independent Noble BLAKE3 supplies the test byte-file
identity. Ajv validates the ZIP plan, and fflate independently verifies output
bytes in the rest of the selection. All 24 tests across query, ZIP, retained
byte-range export, and transport negotiation passed in
20270101T115818930Z-8085-z09n7t.

This source verification leaves the mounted release test pending. It covers
provider waits, and the download still delegates sink close to the selected
browser sink after the final authorized check.
