# Public PDF editor smoke

On December 28 at 03:42 UTC, the actual HTTPS site opened in Chromium and started a one-page PDF 1.7 editor from its blank template. The document title was changed to `Public Pages editor proof`, saved using the toolbar, and reopened through the local file chooser. The reopened editor showed the exact title and one page. Strict pypdf and MuPDF both confirmed the title and page count in the same 1,181-byte Chromium download. Its SHA-256 digest is `85686c95034cfb813f1866d6e397e5b5a56fd6cef23a0d87b760111b150337db`.

The public and local release projection was separately verified across 242 routes. Public smoke covered metadata editing. Visible text insertion and reopening were verified earlier on the same sealed editor asset bytes in the local installed checkout. Source changes staged after the proof remain outside the deployed release. The current focused suite passed 521 checks before the separate CNAME tests.

[Public editor](https://pdf.semio-tech.com/) · [Pages run](https://github.com/usalu/pdf.semio-tech.com/actions/runs/52214797745)
