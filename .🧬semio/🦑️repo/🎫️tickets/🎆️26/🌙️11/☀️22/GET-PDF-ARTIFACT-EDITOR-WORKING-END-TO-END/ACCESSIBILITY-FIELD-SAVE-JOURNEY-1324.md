# Accessibility fields through Save and reopen

The fresh-release forms group requires two more jobs, `accessibility-fields-en` and `accessibility-fields-de`. The jobs open a small unsigned tagged fixture in the editor, change the document title, document language and figure alternative text through their Accessibility panel fields, then Save and reopen through the regular editor commands. The acceptance gate checks the panel's reopened values, document and window identity, console errors, byte lengths and SHA-256 for the input and download. A fresh PDF is required.

The fixture uses an array of structure children. pypdf walks the structure objects and MuPDF walks the cross-references independently. Both check exact title, language and alternative text after parsing the same file. The English title includes accented characters. The two readers agreed on the baseline and both target variants. The oracle rejected the baseline presented as an edited file, the English variant presented as the German variant, and a missing artifact. The focused plan and artifact gate tests passed. These checks cover fixture and evidence validation. The editor journey requires the fresh release.

- [Browser journey](sweep-accessibility-fields.ts)
- [Field vectors](accessibility-field-journey-vectors.json)
- [Independent readers](accessibility-field-journey-oracle.py)
- [Gate tests](accessibility-field-gate.test.mjs)
