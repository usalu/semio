# Saved GAEB requests and bid comparisons

## Workflow

1. Open a locally saved project and choose **Export → GAEB X83**. If the source needs adjustments, prepare a copy and review the projected positions, quantities and units.
2. Choose **Save request and download** and give the request a recognizable name. The browser stores the downloaded bytes, export settings and a reference to the source revision. The record establishes which file was prepared. Delivery and the bidder’s use of that exact file remain unverified.
3. In **Bids → Saved requests**, select the file and choose **Compare replies**. Select the corresponding X84 files. Check the incoming codes against the original project in the unit price table, the Excel workbook and the price transfer preview.
4. Save the comparison locally to keep an independent copy of the X83 and received offers. Removing the request from the saved requests list leaves that copy available. Remove the comparison as well to discard its copy. Browser storage is local to this site and profile. Download the files separately for archival use.

## Transfer rules

The worker regenerates the bill from the recorded revision, settings and file date, verifies its projection after separating native graphics and checks the full saved request through the [stored fingerprint](issue-integrity.md). It reconstructs the projected bill before accepting a mapping. The application rejects changes to specification, original identities, order, quantity, unit, currency or incompatible VAT and commercial terms. A project with only changed prices can still receive a verified bid. If the issued units or quantities differ, choose **New project** on the saved request and review the reply there. No reverse rounding or unit conversion is inferred.

The workbook identifies the request in its summary. The positions sheet shows X83 and source codes together. It matches already verified offers by stable project item ID and calculates section totals from the original hierarchy. The standalone comparison without an issued request continues to require unique codes.

## Evidence

- [Initial audit](issued-audit.md), [request reconstruction and schema checks](issued-verification.md) and [IndexedDB checks](issued-storage.md).
- The browser case saves a renumbered request, checks a byte-for-byte redownload after reload, verifies both codes in the price table and exported workbook, saves a comparison, removes the original request record and reopens the comparison after reload. It applies the offered price and compares the entire resulting project. It changes a specification and verifies that rechecking blocks transfer. It also checks the German exit label at 390 and 1440 CSS pixels.
- The language-neutral bid report fixture exercises repeated source codes, reversed offer order, missing issued positions and changed codes. The independent openpyxl check reads the request title, paired codes, line amount and section amount from the produced workbook. Chrome and Ajv independently exercise browser storage and the storage fixture.
- The browser tests use generated offers. Schema checks and synthetic round trips cannot establish conformance with every supplier or guarantee that a bidder priced the intended request.
