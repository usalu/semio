# Touch-screen XLSX release checks

The candidate matrix now requires the existing open, edit, undo, save, reload, and two-workbook lifecycle in English and German on a 390-pixel touch-enabled Chromium screen. The mobile lanes verify the browser's touch capability, tap cells and document controls, and check saved workbooks with openpyxl. The desktop lanes retain mouse input. The staging gate only accepts a candidate receipt with all fourteen successful lanes.

The neutral fixture failed against the previous twelve-lane matrix in run `20261228T054306356Z-27027-284tpf` and passed against the new declaration in `20261228T054336209Z-27931-fgo8z7`. It also refuses missing or failed touch results. Discovery listed all fourteen lanes in `20261228T054336202Z-27930-tltaew`. Managed Chromium and an independent Playwright device profile confirmed that a tap generates an actual touch pointer event in `20261228T054402016Z-28881-yat62d`.

The workbook lifecycle on the managed release candidate is pending, including both mobile lanes.


The browser harness now uses Chromium's default JSPI configuration. Its independent probe suspended a real WebAssembly import, resolved it asynchronously and observed the return value (42) without the experimental flag. The same browser delivered the touch pointer event in run `20261228T055533739Z-57742-vxogpl`. The two mobile lanes emulate Chromium devices. Safari, Firefox and physical mobile devices remain separate verification targets.


Repository-managed Playwright installed its pinned Firefox and WebKit engines in `20261228T055649429Z-60075-37h42q`. WebKit 27.2 suspended and resumed an actual WebAssembly import under ordinary launch settings in `20261228T060810945Z-80794-tpa9j6`. The real XLSX harness opened its German WebKit context in `20261228T061345230Z-92050-b65542`. The harness accepts `XLSX_BROWSER_ENGINE=webkit` for supplemental receipt-pinned viewer checks. The main fourteen-lane matrix explicitly uses managed Chromium.

The managed Firefox build launches but exits before creating a browser context with “Could not find profile folder.” The failure reproduced with both Playwright's standard and explicit isolated profiles and the registered Playwright CLI. The latest CLI reproduction is `20261228T061157886Z-88445-r450eu`. Firefox workbook verification remains pending.
