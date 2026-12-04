# Native Page Boot Budget

The held `bim-native-pages` source reads the 823,117-byte descriptor under the declared 4 MiB descriptor bound. With 16,384-byte native payload pages this is 51 pages: 50 full pages and a final 3,917-byte page.

The native launch declaration gives startup 67,108,864 fuel and 120,000,000 microseconds, with a retained grant of 33,554,432 items, 2,147,483,648 copy bytes, 1,073,741,824 capacity bytes, 2,147,483,648 release bytes and depth 256. Its retirement reserve has 8,388,608 fuel, 4,194,304 items, 16,777,216 copy bytes, 8,388,608 capacity bytes, 1,073,741,824 release bytes and depth 256. These aggregate values alone do not prove every individual turn quote fits.

The held contiguous reader explicitly transitions through restart before reading the next page, checks stable file extent and page consistency, and verifies the assembled length before publishing. Its typed failures distinguish `Extent`, `ChangedExtent`, and `WrongResult`. While the node remains retained, the held source formatter adds mode, stage, acknowledgement, status, known length, page length and published fields to `WrongResult`. The program bridge still maps source errors to a string without the operation path, so the resulting diagnostic does not by itself identify which manifest or descriptor read failed. Successful normal startup and a loaded descriptor remain the runtime proof.

Sources: `🧰️framework/🔨️modules/🧵️job/📄️payload-pages-and-ledger/🦀️.rs`, `🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🛰️execution-target-artifacts-and-stream/🦀️.rs`, and the held WGPU native entrypoint launch declaration, source I/O owner and program bridge. No build was started for this inspection.
