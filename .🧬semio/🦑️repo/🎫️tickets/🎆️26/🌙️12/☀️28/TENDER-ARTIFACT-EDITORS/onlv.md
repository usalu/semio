# ÖNORM request and response workflow

Choose the ONLV invitation in Export. Saving a local request keeps the downloaded bytes, source revision, standard and export choices. The invitation strips estimate prices, totals and tax from the file, including its optional Semio data. The local record still contains the original estimate. A plain export omits the Semio data. Review the [phase evidence](onlv-phases.md) and [Austrian Standards supplement](https://www.austrian-standards.at/en/products-solutions/additional-services/download-library/supplements-oenorm-a-2063).

In Bids, create an ONLV offer with the bidder name and optional address and number. A saved ONLV request accepts ONLV bids. A saved GAEB X83 accepts X84. Leave the saved request to compare compatible bids in both standards against the current positions. Review prices and bidder details before applying a result. The application keeps each original submission with a saved comparison and verifies it again when reopened. These checks do not authenticate the bidder.

The shared fixture checks CHF 23.38 net and CHF 25.27 gross. A missing VAT declaration keeps the source rate. An explicit conflicting rate on a taxed source blocks transfer. A missing unit price cannot act as a zero bid. A separately valid but incompatible ONLV offer can be reviewed as an independent estimate when local storage is available. Untransferable offers have a paged read-only view with amounts hidden. See [bid validation](onlv-bid.md), [scope audit](onlv-bid-audit.md) and [native editor limits](onlv-native.md).

Two additional browser writer fixtures edited the quantities of a previously exported invitation while retaining external comments. Both the standard-only and supplemented result passed the unmodified 2021 ONLV schema via xmllint. Attempting to write prices into these invitations failed as required.

The new request store distinguishes X83 and ONLV. Earlier development builds used an X83-only store. Those local requests and comparisons lacking format metadata are not migrated. Keep the original request, project and bid files when moving between builds. Browser storage is device and origin specific.
