# Localized XLSX Clipboard Text

Reserved clipboard requests already carry the caller's ephemeral UI axes. Their artifact view now exposes the request locale to each XLSX editor. The shared clipboard parser uses that locale for plain-text numbers and boolean literals. The text writer uses it for the decimal separator. A direct artifact request without a locale uses the invariant text codec.

The native packet still carries the original typed cells. The neutral fixture checks representative English and German inputs, an absent locale, preservation of a value written using the other decimal separator, and typed transfer into an editor using the other locale. The integration law exports the actual result and compares the XLSX values with Calamine. All 32 native clipboard laws passed, including this integration law.

The TSV parser now recognizes a closed quoted field as its own state. After a closing quote, it requires a delimiter, a record boundary or end of input. The existing TSV oracle compiled the production parser and verified ten accepted fixtures and the paste capacity against Python's CSV library. Both implementations refused all four malformed fixtures.

The browser clipboard journey can exercise a localized fractional number using the actual system clipboard and confirm the saved number and copied text. This journey requires a component built after the locale change.

The draft classifier also classifies ordinary text without an intermediate owned string. Its fixture covers locale-specific scientific notation and repeated decimal marks. The production-function oracle matched all 46 cases against Python, measured one allocation for the necessary display string, and measured zero allocations for integer parsing in English, German and the invariant context.
