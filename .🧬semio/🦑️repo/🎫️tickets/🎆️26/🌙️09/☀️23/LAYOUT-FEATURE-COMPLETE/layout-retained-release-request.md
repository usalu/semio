# Layout release from a retained source cut

The ordinary prepared browser build parser previously limited build requests to two DWG variants and rejected an explicit source digest. Layout can now request an ordinary React release build only with its exact retained digest. The Vite build-cut response schema admits Layout while continuing to require the existing digest, execution root and issued release receiver. DWG keeps its original source selection contract. The signed Layout browser fixture remains a separate request.

```sh
repo --language=en dev playground layout react release --build --source-cut=<digest>
```

The shared neutral fixture reproduced the original refusal in `20261228T124338858Z-66004-4wajhq`. It now compares the live request parser and Ajv across exact, missing and malformed digests, wrong renderer and profile, mixed fixture/build flags, preserved DWG behavior, and unrelated variants. A second schema check validates the delivery record. The focused run `20261228T124411159Z-67258-d238w7` passed four tests and 46 assertions including the existing resource budget and cut-channel checks. The request contract is verified at source level. Its full component, Vite and Pages execution is pending browser and build capacity.
The actual Vite consumer also accepts its matching Layout request and refuses a mismatched execution root or a crossed Layout/DWG request. The neutral matrix runs through the real receiver and an independent SQLite oracle. The parser and receiver run passed three tests and 59 assertions in `20261228T125057169Z-83442-x045vs`.
