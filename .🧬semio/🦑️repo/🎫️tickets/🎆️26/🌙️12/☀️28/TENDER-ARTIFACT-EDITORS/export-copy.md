# Export copies

The [initial cross-standard probes](export-constraints.md) found valid SIA quantities that exceed ONLV precision, units too long for GAEB, and numbering not accepted by either XML format.

In the browser, choose **Export** and the destination format. When ordinary output fails and supported changes are available, the dialog offers an export copy. The working bill remains intact. Choose the relevant adjustments and select **Preview export copy**. Check the gross totals, field differences and IDs. Changing inputs invalidates the prepared download. A previous choice to omit supplemental data remains in effect for the same target, including after repeating the preview. Changing formats resets the choices. The X84 button is disabled for adjusted copies because it would otherwise price the working bill.

- Rounding is explicit. ONLV has two decimals for quantities and unit prices. GAEB has three, SIA has three for quantities and two for unit prices. VAT rates use two decimal places. X83 omits prices and VAT. Exact decimal coefficients are rounded to the nearest supported value, with ties away from zero. Small nonzero values can become zero. Confirm changes with the intended recipient. A converted or rounded bill is a different estimate.
- For SIA, enter a rate in CHF for one unit of the working currency. The conversion rounds after multiplying by the rate. The separate project currency action changes the working bill and records its rate in local history. Export-only rates do not enter project history.
- [Numbering](export-numbering.md) and [unit mapping](export-units.md) are explicit. A suggested unit label is a placeholder until entered. Only use an equivalent label with the same scale. Mapping does not change quantity or price. GAEB may require extra sections. The SIA fallback to LE can be replaced through optional mapping.
- GAEB project labels and E1S headings may need shortening. The preview shows what changed. For the complete source keep a separate Tendering file. The optional commercial notices stay with the document wherever supported.
- To price a renumbered request, import the prepared copy as a new project and optionally retain its exact bytes. This path does not offer replacement of the current bill. Use this exported numbering for replies. An incompatible request or a trimmed label cannot be assumed equivalent to its source.

## Evidence

Independent decimal.js results matched the neutral rounding examples, including credits and half units. The SIA example exports to ONLV with a reviewed change from 12.345 to 12.35. A second example combined an invalid position number, the unit “kilograms”, a quantity of 12.3455 and a price of 19.8555. Libxml2 validated its adjusted X82 and unpriced X83 against GAEB DA XML 3.4, and its adjusted ONLV against the Austrian 2021 schema. This validates the sample files only. The browser test checks the actual download, a fresh X83 project, the standard-only metadata choice, and unchanged source fields after CHF and ONLV output.

Inputs beyond representable numerical ranges, unsupported dates, missing required data, incompatible conditions and oversized text can still require editing. An export that fails validation remains unavailable. Standard-only readers may omit extended metadata. This workflow is browser-specific.
