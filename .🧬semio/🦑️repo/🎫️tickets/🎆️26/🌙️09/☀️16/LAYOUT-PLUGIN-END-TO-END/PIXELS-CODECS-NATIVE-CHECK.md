# Pixels Codecs Native Check

The Editor native check `20261212T094755046Z-17775-w89nmu` reported ten errors in pixels codecs. The paged encoder referenced missing shared row-index and reservation-failure helpers and a private CRC helper; the raster lease lacked a funded lookup-depth quote and paged raster retirement referenced a removed constructor.

The encoder now shares the existing contiguous scanline mapping and CRC implementation. Reservation failures preserve original work errors and physical allocation/copy receipts. The lease quotes the depth of its owning sample lookup, and the raster delegates to the existing generic paged-list retirement cursor.

Focused `repo cargo --store=shared --configuration=prototype --parallelism=2 -- check -p semio-framework-pixels-codecs --lib` passed, run `20261212T095051879Z-21135-3fxky9`.

The targeted `paged_uri` tests were queued but cancelled before execution because the capacity broker reported insufficient free memory while another Cargo run was active (`20261212T095126492Z-21760-ruae67`).
