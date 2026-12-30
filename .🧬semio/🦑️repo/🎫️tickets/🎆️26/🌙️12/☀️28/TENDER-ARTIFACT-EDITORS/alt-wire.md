# Browser GAEB X85 wire format

The browser writes a complete, independently priced bill under DA85 3.4. The official X85 schema places the bidder address and award number in `CTR` and the submission date in `AwardInfo/BidDate`. The tender date stays in `BoQInfo/Date`. The Semio companion retains the original client because X85 has no native owner element.

The canonical bill marks its categories, remarks, and positions as `New`. Imports accept complete positions with either `New` or no status. Each priced position requires quantity, unit, and unit price. The reader verifies stated line totals, bill and category totals, and VAT allocations. The browser only enables editing when writing the decoded bill recovers the original XML exactly.

The shared JSON fixture covers mixed and zero prices, and a separate case covers the required empty quantity-unit element. An independent XML parser verified the wire fields, and libxml2 validated mixed, single-rate, and blank-unit exports against the official GAEB DA XML 3.4 September 2026 X85 schema. TypeScript and the adjacent format regression suite passed. Browser and native outputs matched byte-for-byte for the shared mixed- and single-rate cases.
