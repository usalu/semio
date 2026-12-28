# 🔤️ Two Libertinus bold faces waiting for a decision

Open question for the user: may these two font files be added to the repository? Until then `text-weight.json` works without them (bold is refused, EN/DE). After a yes, apply `🧾️edits/text-weight-fonts.json`.

| Item | Value |
|---|---|
| Fonts | Libertinus Serif Bold, Libertinus Serif Bold Italic, Version 7.051 (read from the files' name tables) |
| Copyright | © 2012-2024 The Libertinus Project Authors |
| Source crate | `typst-assets` 0.14.2 (as reported by whoever added the files; the version matches `🧰️framework/Cargo.lock`) |
| Licence | SIL Open Font License 1.1 |

The crate's sources are **missing** from `~/.cargo/registry` on this machine, so neither its licence copy nor its font bytes could be compared with these files. Before adding them, compare the hashes with the crate's `files/fonts/`.

| File | Bytes | SHA-256 |
|---|---|---|
| `🏋️LibertinusSerif-Bold.otf` | 293908 | `0264914210ed51b3231ebc92ce529e9f2e166ba9eebf0cd4a579558690a27b64` |
| `💪️LibertinusSerif-BoldItalic.otf` | 259176 | `47a665259f09f554f5d133d7718cdad43ff462c6a6b2328f38023465e62d57ce` |

## Move, only after "back is done"

Not moved yet. Both files are untracked and not ignored.

- `🧰️framework/🔨️modules/📚️compiler/🌍️world/🔤️fonts/🏋️LibertinusSerif-Bold.otf`
  → `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🗃️waiting-for-decision/fonts/🏋️LibertinusSerif-Bold.otf`
- `🧰️framework/🔨️modules/📚️compiler/🌍️world/🔤️fonts/💪️LibertinusSerif-BoldItalic.otf`
  → `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🗃️waiting-for-decision/fonts/💪️LibertinusSerif-BoldItalic.otf`

The ticket folder is under version control too: a commit that takes it takes the fonts into the repository. Keep them out of commits until the decision, or delete them and take them from the crate again after a yes (the hashes above identify them).

`text-weight-fonts.json` moves them back from the waiting folder to the source paths. If they were never moved, drop its `moves`.

## Licence text

Copied from the repository's tracked `🧰️framework/🔨️modules/📚️compiler/🌍️world/🔤️fonts/LibertinusOFL.txt` (not from the crate):

```text
Copyright © 2012-2024 The Libertinus Project Authors,
with Reserved Font Name "Linux Libertine", "Biolinum", "STIX Fonts".

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```
