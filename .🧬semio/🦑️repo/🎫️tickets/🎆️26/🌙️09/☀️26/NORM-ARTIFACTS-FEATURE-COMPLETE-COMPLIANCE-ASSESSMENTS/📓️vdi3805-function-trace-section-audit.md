# VDI 3805 function trace section

The authored VDI 3805 trace JSON and Rust twin each contain the same 138 item IDs in the same item order. The `VD-27-FUNCTION` item is present in both with the Blatt 27 correction check, but no JSON section lists it. The minimal source correction is to put it in `building-services.specIds` immediately after `VD-27-SCOPE`, beside the other Blatt 27 entries.

The Rust global IDs and item array already contain it, but the manually retained section index rows were not consistently shifted after its insertion. Mapping current indices back to IDs reveals unrelated displaced entries in building-services, water-and-sanitary, storage-records and pipes. Thus adding a single Rust index alone would leave other rows incorrect. Re-render the Rust twin from the corrected JSON using the owned trace producer, under guarded preimages; compare every item and all section ID lists first so current independent entries are preserved. No file was changed during this audit.

Materials browser publication is tracked independently; the held `0ea79e7c1e1de65dc5db7ff80e37391c070bea78a7813e1afb91cebea6ca8170` source verdict still reported zero active Materials browser modules in run `20261212T073121489Z-75074-z0sijw`. No host was started.
