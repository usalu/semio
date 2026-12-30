import CoreGraphics
import CoreText
import Foundation
import PDFKit

let output = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
let label = "Tender Αθήνα Zürich"
let font = CTFontCreateWithName("HelveticaNeue" as CFString, 16, nil)
let style = [kCTFontAttributeName: font] as CFDictionary
let text = CFAttributedStringCreate(nil, label as CFString, style)!
let line = CTLineCreateWithAttributedString(text)
let japanese = "施工計画"
let cjkFont = CTFontCreateWithName("HiraginoSans-W3" as CFString, 16, nil)
let cjkStyle = [kCTFontAttributeName: cjkFont] as CFDictionary
let cjkText = CFAttributedStringCreate(nil, japanese as CFString, cjkStyle)!
let cjkLine = CTLineCreateWithAttributedString(cjkText)
let embedded = output.appendingPathComponent("embedded.pdf")
let locked = output.appendingPathComponent("locked.pdf")

func write(_ file: URL, metadata: CFDictionary?) {
  var bounds = CGRect(x: 0, y: 0, width: 240, height: 120)
  let context = CGContext(file as CFURL, mediaBox: &bounds, metadata)!
  context.beginPDFPage(nil)
  context.textPosition = CGPoint(x: 10, y: 65)
  CTLineDraw(line, context)
  context.textPosition = CGPoint(x: 10, y: 35)
  CTLineDraw(cjkLine, context)
  context.endPDFPage()
  context.closePDF()
}

write(embedded, metadata: nil)
write(locked, metadata: [
  kCGPDFContextUserPassword: "user-preview-test",
  kCGPDFContextOwnerPassword: "owner-preview-test",
  kCGPDFContextEncryptionKeyLength: 128,
] as CFDictionary)

let typed = PDFDocument(url: embedded)!
precondition(typed.pageCount == 1 && typed.page(at: 0)?.string?.contains(label) == true)
let encrypted = PDFDocument(url: locked)!
precondition(encrypted.isLocked && encrypted.isEncrypted)
print("CoreGraphics created embedded and encrypted PDFs. PDFKit confirmed text and encryption.")
