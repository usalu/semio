# Commercial terms in GAEB and ÖNORM source review

The XML review reads commercial values directly from the source alongside the validated position projection. It retains the decimal text as stated and includes applicable bidder and pricing terms, discounts, component prices, position flags and totals, group totals, bill totals and VAT allocations. A reviewed item uses the reader’s position code. Ambiguous source position codes and malformed selected decimal fields cause a review error. Separate allocation and condition codes retain the context when filtering an isolated amount, including the VAT percentage or ONLV tax code where provided.

The review path supports documented mixed VAT values while the editable import still requires one tax rate. Mixed-rate review sets the display model’s tax placeholder to zero and marks the report as limited. The review’s source fields contain only amounts stated in the XML. GAEB bid projections created for review carry no bid application evidence. The review ignores optional Semio companion data and reads the actual standardized XML elements.

The X84 and ONLV fixtures contain two VAT rates, discounts and a stated gross total of 170.63. The X84 includes two prompt-payment conditions and two separately identified priced subdescriptions. The ONLV includes a group adjustment and per-position VAT identifiers. The neutral assertions compare lexical values with an independent fast-xml-parser extraction. Libxml2 validated both complete test documents against publisher XSDs. Fifty targeted source, exchange, bid, invitation and XML transport tests passed alongside strict scoped TypeScript checking.

- [GAEB DA XML 3.4 Leistungsverzeichnis 2026-09](https://www.gaeb.de/de/service/downloads/gaeb-datenaustausch/)
- [Austrian Standards ÖNORM A 2063 2021-03 schema download](https://www.austrian-standards.at/en/products-solutions/additional-services/download-library/supplements-oenorm-a-2063)
