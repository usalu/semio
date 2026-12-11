# DIN/TS 4108-8 steady surface humidity

The building-surface overview now opens a bilingual case for comparing measured indoor relative humidity with the upper limit calculated from the documented air and internal surface temperatures. The case uses the BAFA steady-condition formula at the 80% surface criterion. Missing measurements or their source produce an unverified result. The five-day exposure case sits beside it and remains the route for duration evidence. [DIN/TS 4108-8 scope](https://www.dinmedia.de/de/vornorm/din-ts-4108-8/334887079) · [BAFA energy-adviser formula collection, printed page 4](https://www.bafa.de/SharedDocs/Downloads/DE/Energie/qpeb_formelsammlung.pdf?__blob=publicationFile&v=3#page=6)

Production Rust and the independent SQLite calculation agreed on all 14 boundary and evidence examples. The native integration test exercises the public case registry. The Part 8 cases now compile in their own library, keeping the main DIN 4108 checks unit below the admission limit. The current source limit check reported 3,870 of 4,000 active lines and no unit over the limit.

The static route suite passed 10 tests with 133 assertions. All 15 structured overview schemas and generated Rust tables passed. The managed integration test and hosted browser case remain pending.
